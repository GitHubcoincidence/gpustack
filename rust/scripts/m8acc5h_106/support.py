"""Fail-closed helpers shared by the M8-ACC.5H orchestration tools."""

import hashlib
import json
import os
import re
import stat
import subprocess
import time
import urllib.error
import urllib.request
from pathlib import Path
from typing import Any, Dict, List, Optional, Tuple

from config import Config


class GateError(RuntimeError):
    """Raised when a frozen precondition or identity no longer matches."""


# Linux marks accepting AF_UNIX sockets with SO_ACCEPTCON's 0x10000 flag in
# /proc/net/unix. Connected peers can repeat the same pathname without that flag.
UNIX_LISTENER_COUNTER = '''def count_unix_listeners(lines, path):
    listeners = 0
    for line in lines:
        parts = line.split()
        if len(parts) < 8 or parts[-1] != path:
            continue
        try:
            flags = int(parts[3], 16)
        except ValueError:
            continue
        if flags & 0x10000:
            listeners += 1
    return listeners
'''


def require(condition: bool, message: str) -> None:
    """Reject the current operation when one formal invariant is false."""
    if not condition:
        raise GateError(message)


def sha256_file(path: Path) -> str:
    """Hash one regular file without following a replacement symlink."""
    require(path.is_file() and not path.is_symlink(), f'not a regular file: {path}')
    digest = hashlib.sha256()
    with path.open('rb') as stream:
        for block in iter(lambda: stream.read(1024 * 1024), b''):
            digest.update(block)
    return digest.hexdigest()


def private_file(path: Path) -> None:
    """Require a caller-owned 0600 single-link credential file."""
    info = path.lstat()
    require(stat.S_ISREG(info.st_mode), f'credential is not regular: {path}')
    require(not path.is_symlink(), f'credential is a symlink: {path}')
    require(stat.S_IMODE(info.st_mode) == 0o600, f'credential mode is not 0600: {path}')
    require(info.st_nlink == 1, f'credential link count is not one: {path}')
    require(info.st_uid == os.getuid(), f'credential owner is not the caller: {path}')


def run(
    arguments: List[str],
    cwd: Optional[Path] = None,
    timeout: int = 60,
    input_text: Optional[str] = None,
) -> subprocess.CompletedProcess[str]:
    """Run one argv-only command and retain bounded text output for evidence."""
    return subprocess.run(
        arguments,
        cwd=cwd,
        input=input_text,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
        timeout=timeout,
        check=False,
    )


def remote(
    config: Config, script: str, timeout: int = 60
) -> subprocess.CompletedProcess[str]:
    """Execute a fixed Bash program over the protected non-interactive SSH key."""
    return run(config.ssh_command(), timeout=timeout, input_text=script)


def canonicalize_docker_snapshot(value: str) -> str:
    """Normalize unordered Docker CLI fields before comparing daemon inventory."""
    sections: Dict[str, Dict[str, Dict[str, Any]]] = {
        'containers': {},
        'images': {},
    }
    current: Optional[str] = None
    seen_sections = set()
    for line in value.splitlines():
        if line == '[containers]':
            require(
                'containers' not in seen_sections, 'Docker snapshot section repeats'
            )
            current = 'containers'
            seen_sections.add(current)
            continue
        if line == '[images]':
            require('images' not in seen_sections, 'Docker snapshot section repeats')
            current = 'images'
            seen_sections.add(current)
            continue
        require(current is not None and line, 'Docker snapshot structure is invalid')
        item = json.loads(line)
        require(isinstance(item, dict), 'Docker snapshot entry is not an object')
        identity = item.get('ID')
        require(
            isinstance(identity, str) and identity,
            'Docker snapshot entry identity is missing',
        )
        require(
            identity not in sections[current], 'Docker snapshot identity is repeated'
        )
        for field in ('Labels', 'Mounts', 'Networks', 'Ports'):
            field_value = item.get(field)
            if isinstance(field_value, str):
                item[field] = ','.join(
                    sorted(
                        part.strip() for part in field_value.split(',') if part.strip()
                    )
                )
        sections[current][identity] = item

    require(
        seen_sections == set(sections), 'Docker snapshot does not contain both sections'
    )

    lines: List[str] = []
    for section in ('containers', 'images'):
        lines.append(f'[{section}]')
        for identity in sorted(sections[section]):
            lines.append(
                json.dumps(
                    sections[section][identity],
                    ensure_ascii=False,
                    separators=(',', ':'),
                    sort_keys=True,
                )
            )
    return '\n'.join(lines) + '\n'


def api_json(
    method: str,
    url: str,
    credential_file: Path,
    body: Optional[Any] = None,
) -> Tuple[int, Any]:
    """Call one Server endpoint without exposing the API key in argv or evidence."""
    private_file(credential_file)
    token = credential_file.read_text(encoding='utf-8').strip()
    require(token and '\n' not in token and '\r' not in token, 'API key is malformed')
    try:
        return bearer_json(method, url, token, body)
    finally:
        token = ''


def bearer_json(
    method: str, url: str, token: str, body: Optional[Any] = None
) -> Tuple[int, Any]:
    """Call one JSON endpoint with an in-memory token that is never logged."""
    require(
        token and '\n' not in token and '\r' not in token, 'Bearer token is malformed'
    )
    data = None if body is None else json.dumps(body).encode('utf-8')
    headers = {'Authorization': f'Bearer {token}', 'Accept': 'application/json'}
    if data is not None:
        headers['Content-Type'] = 'application/json'
    request = urllib.request.Request(
        url,
        data=data,
        method=method,
        headers=headers,
    )
    try:
        with urllib.request.urlopen(request, timeout=15) as response:
            body = response.read(4 * 1024 * 1024)
            return response.status, json.loads(body or b'null')
    except urllib.error.HTTPError as error:
        body = error.read(1024 * 1024)
        try:
            value: Any = json.loads(body or b'null')
        except json.JSONDecodeError:
            value = {'error': 'non-JSON error response'}
        return error.code, value


def resource_items(value: Any) -> List[Dict[str, Any]]:
    """Normalize the two list shapes observed from the Rust Server."""
    if isinstance(value, list):
        return [item for item in value if isinstance(item, dict)]
    if isinstance(value, dict) and isinstance(value.get('items'), list):
        return [item for item in value['items'] if isinstance(item, dict)]
    raise GateError('Server resource list has an unsupported shape')


def parse_manifest(path: Path) -> Dict[str, str]:
    """Load the frozen basename-to-SHA map and reject ambiguous entries."""
    values: Dict[str, str] = {}
    for line in path.read_text(encoding='utf-8').splitlines():
        digest, name = line.split('  ', 1)
        require(len(digest) == 64, 'model manifest contains an invalid digest')
        require(
            '/' not in name and name not in values, 'model manifest name is invalid'
        )
        values[name] = digest
    return values


def validate_authorization(
    path: Path, expected_head: str, preflight_manifest_sha256: str, stage: str
) -> Dict[str, Any]:
    """Bind a one-time approval to the exact source and preflight evidence."""
    private_file(path)
    value = json.loads(path.read_text(encoding='utf-8'))
    require(value.get('stage') == stage, 'authorization stage does not match')
    require(value.get('approved') is True, 'authorization is not approved')
    require(
        value.get('expected_head') == expected_head, 'authorization HEAD does not match'
    )
    require(
        value.get('preflight_manifest_sha256') == preflight_manifest_sha256,
        'authorization preflight manifest does not match',
    )
    nonce = value.get('nonce')
    require(isinstance(nonce, str) and nonce.strip(), 'authorization nonce is missing')
    return value


def verify_manifest(root: Path, expected_sha256: str) -> None:
    """Verify the sealed evidence identity before allowing a later stage."""
    require(
        root.is_dir() and not root.is_symlink(), 'evidence directory is unavailable'
    )
    manifest = root / 'manifest.sha256'
    require(
        sha256_file(manifest) == expected_sha256, 'evidence manifest identity drifted'
    )
    for line in manifest.read_text(encoding='utf-8').splitlines():
        digest, name = line.split('  ', 1)
        require(
            '/' not in name and name != 'manifest.sha256', 'manifest entry is invalid'
        )
        target = root / name
        require(
            target.is_file() and not target.is_symlink(), 'evidence file is unavailable'
        )
        require(sha256_file(target) == digest, f'evidence file drifted: {name}')


class Evidence:
    """Create a protected, immutable-by-convention evidence directory."""

    def __init__(self, path: Path) -> None:
        require(
            not path.exists() and not path.is_symlink(), 'evidence path is occupied'
        )
        path.mkdir(mode=0o700, parents=True)
        self.path = path

    def text(self, name: str, value: str) -> None:
        """Write one protected UTF-8 evidence file."""
        target = self.path / name
        target.write_text(value, encoding='utf-8')
        target.chmod(0o600)

    def json(self, name: str, value: Any) -> None:
        """Write one deterministic protected JSON evidence file."""
        self.text(
            name, json.dumps(value, ensure_ascii=False, indent=2, sort_keys=True) + '\n'
        )

    def command(
        self,
        name: str,
        arguments: List[str],
        cwd: Optional[Path] = None,
        timeout: int = 60,
        input_text: Optional[str] = None,
    ) -> subprocess.CompletedProcess[str]:
        """Run and record one command whose argv contains no secrets."""
        result = run(arguments, cwd=cwd, timeout=timeout, input_text=input_text)
        self.text(f'{name}.stdout', result.stdout)
        self.text(f'{name}.stderr', result.stderr)
        self.text(f'{name}.exit', f'{result.returncode}\n')
        return result

    def seal(self) -> str:
        """Hash every evidence file and return the manifest file identity."""
        secret_patterns = (
            re.compile(rb'gpustack_[A-Za-z0-9_]{20,}'),
            re.compile(rb'Authorization:\s*Bearer', re.IGNORECASE),
            re.compile(rb'BEGIN [A-Z ]*PRIVATE KEY'),
            re.compile(rb'"(?:registration_)?token"\s*:', re.IGNORECASE),
        )
        lines = []
        for path in sorted(self.path.iterdir(), key=lambda item: item.name):
            if path.name == 'manifest.sha256':
                continue
            require(
                path.is_file() and not path.is_symlink(),
                'evidence contains non-file data',
            )
            data = path.read_bytes()
            require(
                not any(pattern.search(data) for pattern in secret_patterns),
                f'evidence secret scan failed: {path.name}',
            )
            lines.append(f'{sha256_file(path)}  {path.name}')
        self.text('manifest.sha256', '\n'.join(lines) + '\n')
        return sha256_file(self.path / 'manifest.sha256')


def _validate_control_path(config: Config) -> bool:
    """Validate the caller-owned SSH directory and any existing control socket."""
    path = config.ssh_control_path
    parent = path.parent
    require(parent.exists(), 'SSH control parent does not exist')
    parent_info = parent.lstat()
    require(stat.S_ISDIR(parent_info.st_mode), 'SSH control parent is not a directory')
    require(not parent.is_symlink(), 'SSH control parent is a symlink')
    require(parent_info.st_uid == os.getuid(), 'SSH control parent owner drifted')
    require(
        stat.S_IMODE(parent_info.st_mode) & 0o077 == 0,
        'SSH control parent is accessible by other users',
    )
    if not os.path.lexists(path):
        return False
    info = path.lstat()
    require(stat.S_ISSOCK(info.st_mode), 'SSH control path is not a socket')
    require(info.st_uid == os.getuid(), 'SSH control socket owner drifted')
    require(info.st_nlink == 1, 'SSH control socket link count drifted')
    return True


def require_ssh_master(config: Config) -> None:
    """Fail before a remote operation when its frozen control session is absent."""
    require(_validate_control_path(config), 'SSH control socket is absent')
    checked = run(config.ssh_master_command('check'), timeout=15)
    require(checked.returncode == 0, 'SSH control master is unavailable')


def _prepare_forward_socket_script(config: Config) -> str:
    """Return the fail-closed stale Unix socket cleanup used before SSH starts."""
    return f'''set -o errexit -o nounset -o pipefail
python3 - <<'PY'
import os
import stat

path = {str(config.remote_server_socket)!r}
try:
    info = os.lstat(path)
except FileNotFoundError:
    print('state=absent')
    raise SystemExit(0)
if not stat.S_ISSOCK(info.st_mode):
    raise SystemExit('reserved forward path is not a socket')
if info.st_uid != 0 or stat.S_IMODE(info.st_mode) != 0o600 or info.st_nlink != 1:
    raise SystemExit('reserved forward socket metadata drifted')
active = sum(
    1
    for line in open('/proc/net/unix', encoding='utf-8')
    if line.split() and line.split()[-1] == path
)
if active:
    raise SystemExit('reserved forward socket is active')
os.unlink(path)
print('state=stale_removed')
PY
'''


def _validate_forward_socket(
    config: Config, evidence: Evidence, name: str
) -> None:
    """Require the active SSH Unix forward and prove no TCP tunnel is exposed."""
    result = evidence.command(
        name,
        config.ssh_command(),
        input_text=f'''set -o errexit -o nounset -o pipefail
python3 - <<'PY'
import os
import stat

path = {str(config.remote_server_socket)!r}
info = os.lstat(path)
if not stat.S_ISSOCK(info.st_mode):
    raise SystemExit('forward path is not a socket')
if info.st_uid != 0 or stat.S_IMODE(info.st_mode) != 0o600 or info.st_nlink != 1:
    raise SystemExit('forward socket metadata drifted')
{UNIX_LISTENER_COUNTER}
with open('/proc/net/unix', encoding='utf-8') as stream:
    listeners = count_unix_listeners(stream, path)
if listeners != 1:
    raise SystemExit('forward socket listener count drifted')
print('socket_state=ready')
PY
test -z "$(ss -lnt "sport = :{config.remote_server_port}" | tail -n +2)"
printf 'tcp_listener_state=absent\n'
''',
        timeout=30,
    )
    require(result.returncode == 0, 'SSH Unix forward validation failed')
    require(
        result.stdout.splitlines()
        == ['socket_state=ready', 'tcp_listener_state=absent'],
        'SSH Unix forward evidence drifted',
    )


def ensure_ssh_master(
    config: Config,
    evidence: Evidence,
    name: str,
    attempts: Optional[int] = None,
    retry_delay: Optional[int] = None,
) -> None:
    """Reuse or establish one control master using connection-only retries."""
    private_file(config.ssh_key_file)
    attempts = config.ssh_master_attempts if attempts is None else attempts
    retry_delay = config.ssh_master_retry_delay if retry_delay is None else retry_delay
    require(attempts > 0 and retry_delay >= 0, 'SSH retry policy is invalid')

    if _validate_control_path(config):
        checked = evidence.command(
            f'{name}-existing-check',
            config.ssh_master_command('check'),
            timeout=15,
        )
        require(checked.returncode == 0, 'existing SSH control socket is stale')
        try:
            _validate_forward_socket(config, evidence, f'{name}-existing-forward')
        except Exception:
            try:
                close_ssh_master(config, evidence, f'{name}-invalid-forward')
            except Exception as cleanup_error:
                evidence.text(
                    f'{name}-invalid-forward-cleanup.txt',
                    f'{type(cleanup_error).__name__}: {cleanup_error}\n',
                )
            raise
        evidence.text(f'{name}-result.txt', 'state=reused\n')
        return

    for attempt in range(1, attempts + 1):
        prepared = evidence.command(
            f'{name}-socket-prepare-{attempt}',
            config.ssh_direct_command(),
            timeout=120,
            input_text=_prepare_forward_socket_script(config),
        )
        if prepared.returncode != 0:
            if attempt < attempts:
                time.sleep(retry_delay)
                continue
            raise GateError('SSH Unix forward path could not be prepared')
        require(
            prepared.stdout.strip() in ('state=absent', 'state=stale_removed'),
            'SSH Unix forward preparation evidence drifted',
        )
        started = evidence.command(
            f'{name}-start-{attempt}',
            config.ssh_master_start_command(),
            timeout=120,
        )
        if _validate_control_path(config):
            checked = evidence.command(
                f'{name}-check-{attempt}',
                config.ssh_master_command('check'),
                timeout=15,
            )
            if checked.returncode == 0:
                try:
                    _validate_forward_socket(
                        config, evidence, f'{name}-forward-{attempt}'
                    )
                except Exception:
                    close_ssh_master(
                        config, evidence, f'{name}-invalid-forward-{attempt}'
                    )
                    raise
                evidence.text(
                    f'{name}-result.txt', f'state=started\nattempt={attempt}\n'
                )
                return
            raise GateError('new SSH control master failed its local check')
        require(
            started.returncode != 0,
            'SSH master start reported success without creating its socket',
        )
        if attempt < attempts:
            time.sleep(retry_delay)
    raise GateError('SSH control master could not be established')


def close_ssh_master(config: Config, evidence: Evidence, name: str) -> None:
    """Unlink the exact Unix forward, close its master, and prove zero residue."""
    if not _validate_control_path(config):
        checked = evidence.command(
            f'{name}-socket-absent',
            config.ssh_direct_command(),
            timeout=120,
            input_text=_prepare_forward_socket_script(config),
        )
        require(checked.returncode == 0, 'stale SSH Unix forward cleanup failed')
        evidence.text(f'{name}-result.txt', 'state=already_absent\n')
        return
    unlinked = evidence.command(
        f'{name}-forward-unlink',
        config.ssh_command(),
        timeout=30,
        input_text=f'''set -o errexit -o nounset -o pipefail
python3 - <<'PY'
import os
import stat

path = {str(config.remote_server_socket)!r}
info = os.lstat(path)
if not stat.S_ISSOCK(info.st_mode):
    raise SystemExit('forward path is not a socket')
if info.st_uid != 0 or stat.S_IMODE(info.st_mode) != 0o600 or info.st_nlink != 1:
    raise SystemExit('forward socket metadata drifted')
{UNIX_LISTENER_COUNTER}
with open('/proc/net/unix', encoding='utf-8') as stream:
    listeners = count_unix_listeners(stream, path)
if listeners != 1:
    raise SystemExit('forward socket listener count drifted')
os.unlink(path)
print('state=unlinked')
PY
''',
    )
    closed = evidence.command(
        f'{name}-exit', config.ssh_master_command('exit'), timeout=30
    )
    require(closed.returncode == 0, 'SSH control master exit failed')
    deadline = time.monotonic() + 5
    while os.path.lexists(config.ssh_control_path) and time.monotonic() < deadline:
        time.sleep(0.1)
    require(
        not os.path.lexists(config.ssh_control_path),
        'SSH control socket remains after exit',
    )
    require(unlinked.returncode == 0, 'SSH Unix forward unlink failed')
    verified = evidence.command(
        f'{name}-remote-absence',
        config.ssh_direct_command(),
        timeout=120,
        input_text=f'''set -o errexit -o nounset -o pipefail
test ! -e {config.remote_server_socket} && test ! -L {config.remote_server_socket}
test -z "$(ss -lnt "sport = :{config.remote_server_port}" | tail -n +2)"
printf 'state=absent\n'
''',
    )
    require(
        verified.returncode == 0 and verified.stdout.strip() == 'state=absent',
        'SSH tunnel residue remains after exit',
    )
    evidence.text(f'{name}-result.txt', 'state=closed\n')
