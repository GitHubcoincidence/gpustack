#!/usr/bin/env python3
"""Formal execution, exact cleanup, and audit for M8-ACC.5H."""

import argparse
import base64
import json
import re
import shlex
import subprocess
import sys
import threading
import time
import urllib.error
import urllib.request
from pathlib import Path
from typing import Any, Dict, List, Optional, Tuple

from config import Config
import support


FORMAL_STAGE = 'M8-ACC.5H-Z100L-numpy1-segstride1-managed-vllm-formal'
CLEANUP_STAGE = 'M8-ACC.5H-Z100L-numpy1-segstride1-managed-vllm-cleanup'
AUDIT_STAGE = 'M8-ACC.5H-Z100L-numpy1-segstride1-managed-vllm-post-audit'
WORKER_STATE_SEQUENCE = ['pending', 'scheduled', 'initializing', 'starting', 'running']
NATURAL_CHAT_CASES: Tuple[Tuple[str, str, str], ...] = (
    ('arithmetic', 'What is 2 + 2? Reply with only the number.', '4'),
    (
        'capital',
        'What is the capital of France? Reply with only the city name.',
        'Paris',
    ),
)


class ModelInstanceWatch:
    """Capture Server-Sent Events without putting the management key in argv."""

    def __init__(self, config: Config) -> None:
        self.config = config
        self.events: List[Any] = []
        self.error: Optional[str] = None
        self._response: Optional[Any] = None
        self._stop = threading.Event()
        self._thread = threading.Thread(target=self._run, daemon=True)

    def start(self) -> None:
        """Start the watch before creating the target Model."""
        self._thread.start()
        time.sleep(1)
        support.require(self.error is None, f'ModelInstance watch failed: {self.error}')

    def stop(self) -> None:
        """Close the response so a blocked iterator can exit promptly."""
        self._stop.set()
        if self._response is not None:
            self._response.close()
        self._thread.join(timeout=10)

    def states(self, model_id: int) -> List[str]:
        """Extract target states in wire order from nested event envelopes."""
        states: List[str] = []
        for event in self.events:
            stack = [event]
            while stack:
                value = stack.pop()
                if isinstance(value, dict):
                    if value.get('model_id') == model_id and isinstance(
                        value.get('state'), str
                    ):
                        state = value['state'].lower()
                        if not states or states[-1] != state:
                            states.append(state)
                        break
                    stack.extend(reversed(list(value.values())))
                elif isinstance(value, list):
                    stack.extend(reversed(value))
        return states

    def _run(self) -> None:
        token = ''
        try:
            support.private_file(self.config.api_key_file)
            token = self.config.api_key_file.read_text(encoding='utf-8').strip()
            request = urllib.request.Request(
                f'{self.config.server_url}v2/model-instances?watch=true',
                headers={'Authorization': f'Bearer {token}'},
            )
            with urllib.request.urlopen(request, timeout=120) as response:
                self._response = response
                for raw in response:
                    if self._stop.is_set():
                        break
                    line = raw.decode('utf-8', errors='replace').strip()
                    if line.startswith('data:'):
                        line = line[5:].strip()
                    if not line or line.startswith(':'):
                        continue
                    try:
                        self.events.append(json.loads(line))
                    except json.JSONDecodeError:
                        continue
        except Exception as error:
            if not self._stop.is_set():
                self.error = f'{type(error).__name__}: {error}'
        finally:
            token = ''
            self._response = None


def require_state_sequence(states: List[str]) -> None:
    """Require every Worker-owned managed state in order."""
    cursor = 0
    for state in states:
        if (
            cursor < len(WORKER_STATE_SEQUENCE)
            and state == WORKER_STATE_SEQUENCE[cursor]
        ):
            cursor += 1
    support.require(
        cursor == len(WORKER_STATE_SEQUENCE),
        f'Worker lifecycle is incomplete: {states}',
    )


def evidence_remote(
    config: Config,
    evidence: support.Evidence,
    name: str,
    script: str,
    timeout: int,
    check: bool = True,
) -> subprocess.CompletedProcess[str]:
    """Run one remote program and record only its non-secret output."""
    support.require_ssh_master(config)
    result = support.remote(config, script, timeout=timeout)
    evidence.text(f'{name}.stdout', result.stdout)
    evidence.text(f'{name}.stderr', result.stderr)
    evidence.text(f'{name}.exit', f'{result.returncode}\n')
    if check:
        support.require(result.returncode == 0, f'remote command failed: {name}')
    return result


def evidence_remote_direct(
    config: Config,
    evidence: support.Evidence,
    name: str,
    script: str,
    timeout: int,
) -> subprocess.CompletedProcess[str]:
    """Run cleanup over an independent SSH connection before validating the tunnel."""
    result = evidence.command(
        name,
        config.ssh_direct_command(),
        timeout=timeout,
        input_text=script,
    )
    support.require(result.returncode == 0, f'direct remote command failed: {name}')
    return result


def remote_json(
    config: Config,
    evidence: support.Evidence,
    name: str,
    script: str,
    timeout: int = 120,
) -> Any:
    """Run a remote program whose stdout is exactly one JSON value."""
    result = evidence_remote(config, evidence, name, script, timeout)
    try:
        return json.loads(result.stdout)
    except json.JSONDecodeError as error:
        raise support.GateError(f'remote JSON is malformed: {name}') from error


def write_state(evidence: support.Evidence, state: Dict[str, Any]) -> None:
    """Persist the minimum identity needed by independent cleanup."""
    evidence.json('runtime-state.json', state)


def validate_repo(config: Config, expected_head: str, preflight: Path) -> str:
    """Bind runtime execution to the source and binary sealed by preflight."""
    for arguments, expected in (
        (['git', 'branch', '--show-current'], 'codex/rust-worker'),
        (['git', 'rev-parse', 'HEAD'], expected_head),
        (['git', 'rev-parse', 'origin/codex/rust-worker'], expected_head),
        (['git', 'status', '--porcelain'], ''),
    ):
        result = support.run(arguments, cwd=config.repo)
        support.require(result.returncode == 0, f'Git command failed: {arguments}')
        support.require(
            result.stdout.strip() == expected, f'Git identity drifted: {arguments}'
        )
    binary = json.loads((preflight / 'binary.json').read_text(encoding='utf-8'))
    binary_sha = binary.get('sha256')
    support.require(isinstance(binary_sha, str), 'preflight binary identity is missing')
    support.require(
        support.sha256_file(config.binary) == binary_sha, 'Worker binary drifted'
    )
    version = support.run(
        [str(config.binary), '--output', 'json', 'version'], cwd=config.repo
    )
    support.require(version.returncode == 0, 'Worker version query failed')
    support.require(
        json.loads(version.stdout).get('git_commit') == expected_head[:12],
        'Worker binary commit drifted',
    )
    return binary_sha


def server_items(config: Config, resource: str) -> List[Dict[str, Any]]:
    """Read one complete management list and normalize its shape."""
    code, value = support.api_json(
        'GET', f'{config.server_url}v2/{resource}?page=-1', config.api_key_file
    )
    support.require(code == 200, f'{resource} list returned HTTP {code}')
    return support.resource_items(value)


def named_item(config: Config, resource: str, name: str) -> Optional[Dict[str, Any]]:
    """Return at most one exact named Server resource."""
    matches = [
        item for item in server_items(config, resource) if item.get('name') == name
    ]
    support.require(len(matches) <= 1, f'{resource} identity is ambiguous: {name}')
    return matches[0] if matches else None


def wait_named_item(
    config: Config, resource: str, name: str, timeout: int
) -> Dict[str, Any]:
    """Wait for one exact Server resource without issuing a duplicate create."""
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        found = named_item(config, resource, name)
        if found is not None:
            return found
        time.sleep(1)
    raise support.GateError(f'{resource} did not appear: {name}')


def assert_targets_absent(config: Config) -> None:
    """Prevent a retry from taking ownership of an earlier resource."""
    for resource, name in (
        ('clusters', config.cluster_name),
        ('workers', config.worker_name),
        ('models', config.model_name),
    ):
        support.require(
            named_item(config, resource, name) is None, f'{resource} exists'
        )


def worker_command(config: Config) -> List[str]:
    """Build the exact Worker argv used on the Hygon host."""
    return [
        str(config.remote_binary),
        '--output',
        'json',
        'worker',
        '--server-url',
        config.remote_server_url,
        '--worker-name',
        config.worker_name,
        '--worker-hostname',
        config.hygon_hostname,
        '--worker-ip',
        config.worker_ip,
        '--worker-ifname',
        config.worker_ifname,
        '--worker-port',
        str(config.worker_port),
        '--metrics-port',
        str(config.metrics_port),
        '--token-file',
        str(config.remote_token_file),
        '--data-dir',
        str(config.remote_worker_data),
        '--log-dir',
        str(config.remote_worker_logs),
        '--docker-socket',
        str(config.remote_docker_socket),
        'run',
    ]


def install_remote_secret(config: Config, token: str) -> None:
    """Install the Cluster token over SSH stdin without exposing it in argv."""
    support.require_ssh_master(config)
    encoded = base64.b64encode(token.encode('utf-8')).decode('ascii')
    script = f'''set -o errexit -o nounset -o pipefail
umask 077
target={shlex.quote(str(config.remote_token_file))}
tmp="${{target}}.tmp.$$"
printf '%s' {shlex.quote(encoded)} | base64 --decode > "$tmp"
chmod 0600 "$tmp"
mv -f "$tmp" "$target"
test "$(stat -c '%a:%U:%h' "$target")" = '600:root:1'
'''
    result = support.remote(config, script, timeout=120)
    support.require(result.returncode == 0, 'Cluster token installation failed')


def require_stable_remote_session(config: Config, evidence: support.Evidence) -> None:
    """Require a two-minute read-only SSH and Unix-forward reachability window."""
    for sample in range(1, config.ssh_stability_samples + 1):
        result = evidence_remote(
            config,
            evidence,
            f'ssh-stability-{sample}',
            f'''set -o errexit -o nounset -o pipefail
printf 'hostname=%s\\n' "$(hostname)"
printf 'server_health=%s\\n' "$(curl --silent --show-error --max-time 10 --unix-socket {config.remote_server_socket} --output /dev/null --write-out '%{{http_code}}' http://localhost/healthz)"
printf 'server_tcp_listeners=%s\\n' "$(ss -lnt "sport = :{config.remote_server_port}" | tail -n +2 | wc -l)"
''',
            timeout=60,
        )
        support.require(
            result.stdout.splitlines()
            == [
                f'hostname={config.hygon_hostname}',
                'server_health=200',
                'server_tcp_listeners=0',
            ],
            'SSH stability sample drifted',
        )
        if sample < config.ssh_stability_samples:
            time.sleep(config.ssh_stability_interval)
    evidence.json(
        'ssh-stability-summary.json',
        {
            'interval_seconds': config.ssh_stability_interval,
            'samples': config.ssh_stability_samples,
            'window_seconds': (
                (config.ssh_stability_samples - 1) * config.ssh_stability_interval
            ),
        },
    )


def remote_pre_mutation_gate(config: Config, evidence: support.Evidence) -> None:
    """Repeat the volatile host checks immediately before creating resources."""
    image_digest = config.runner_image.split(':', 1)[1]
    script = f'''set -o errexit -o nounset -o pipefail
for path in {config.remote_root} {config.remote_run_root} {config.remote_evidence}; do
  test ! -e "$path" && test ! -L "$path"
done
for port in {config.worker_port} {config.metrics_port} {config.remote_server_port}; do
  test -z "$(ss -lnt "sport = :$port" | tail -n +2)"
done
test "$(curl --silent --show-error --max-time 10 --unix-socket {config.remote_server_socket} --output /dev/null --write-out '%{{http_code}}' http://localhost/healthz)" = 200
test "$(pgrep -af '[g]pustack-rs|[d]ockerd.*m8acc5h|[l]oopback_proxy.py' | wc -l)" = 0
test "$(pgrep -af '[d]ockerd.*dtk26.04-z100l-source-build/docker-data' | wc -l)" = 0
test "$(awk -v p='{config.remote_docker_data}' '$5 == p || index($5, p "/") == 1 {{ count++ }} END {{ print count + 0 }}' /proc/self/mountinfo)" = 0
test -d {config.remote_docker_cache} && test ! -L {config.remote_docker_cache}
test "$(readlink -f {config.remote_docker_cache})" = {config.remote_docker_cache}
test "$(stat -c '%a:%u' {config.remote_docker_cache})" = 710:0
cache_image_config={config.remote_docker_data}/image/overlay2/imagedb/content/sha256/{image_digest}
test -f "$cache_image_config" && test ! -L "$cache_image_config"
test "$(sha256sum "$cache_image_config" | cut -d' ' -f1)" = {image_digest}
/opt/hyhal/bin/hy-smi
'''
    result = evidence_remote(config, evidence, 'volatile-remote-gate', script, 180)
    for index in (0, 1):
        pattern = rf'^{index}\s+.*\s0%\s+0\.0%\s+Normal\s*$'
        support.require(
            re.search(pattern, result.stdout, re.MULTILINE) is not None,
            f'DCU{index} is no longer idle',
        )


def create_cluster(config: Config, evidence: support.Evidence) -> Tuple[int, str]:
    """Create the unique Cluster and return its in-memory registration token."""
    request = {
        'name': config.cluster_name,
        'description': config.cluster_description,
        'provider': 'Docker',
    }
    code, cluster = support.api_json(
        'POST', f'{config.server_url}v2/clusters', config.api_key_file, request
    )
    evidence.json('cluster-create-request.json', request)
    evidence.json('cluster-create-response.json', cluster)
    support.require(
        code in (200, 201) and isinstance(cluster, dict), 'Cluster create failed'
    )
    support.require(cluster.get('name') == config.cluster_name, 'Cluster name drifted')
    support.require(cluster.get('provider') == 'Docker', 'Cluster provider drifted')
    cluster_id = cluster.get('id')
    support.require(
        isinstance(cluster_id, int) and cluster_id > 0, 'Cluster ID is invalid'
    )
    code, registration = support.api_json(
        'GET',
        f'{config.server_url}v2/clusters/{cluster_id}/registration-token',
        config.api_key_file,
    )
    support.require(
        code == 200 and isinstance(registration, dict), 'registration token GET failed'
    )
    token = registration.get('token')
    support.require(
        isinstance(token, str) and token.strip(), 'registration token is missing'
    )
    evidence.json(
        'registration-token-metadata.json',
        {
            'server_url': registration.get('server_url'),
            'image': registration.get('image'),
            'env_keys': sorted((registration.get('env') or {}).keys()),
            'args_count': len(registration.get('args') or []),
            'token_present': True,
        },
    )
    return cluster_id, token


def prepare_remote(config: Config, evidence: support.Evidence, binary_sha: str) -> None:
    """Copy sealed runtime files and publish them only after hash verification."""
    script = f'''set -o errexit -o nounset -o pipefail
umask 077
test ! -e {config.remote_root} && test ! -L {config.remote_root}
test ! -e {config.remote_run_root} && test ! -L {config.remote_run_root}
test ! -e {config.remote_evidence} && test ! -L {config.remote_evidence}
install -d -m 0700 {config.remote_root} {config.remote_run_root} {config.remote_evidence}
install -d -m 0700 {config.remote_root}/bin {config.remote_worker_data} {config.remote_worker_logs}
python3 - <<'PY'
import stat
from pathlib import Path

cache = Path({str(config.remote_docker_cache)!r})
for path in (cache.parent, cache, Path({str(config.remote_docker_data)!r})):
    if not path.exists() and not path.is_symlink():
        raise SystemExit(f'required persistent Docker cache is absent: {{path}}')
    info = path.lstat()
    if not stat.S_ISDIR(info.st_mode) or path.is_symlink() or path.resolve() != path:
        raise SystemExit(f'unsafe persistent Docker cache: {{path}}')
    if info.st_uid != 0 or stat.S_IMODE(info.st_mode) & 0o022:
        raise SystemExit(f'persistent Docker cache is writable by another user: {{path}}')
PY
'''
    evidence_remote(config, evidence, 'remote-directories', script, 120)
    copied = evidence.command(
        'worker-binary-copy',
        config.scp_command(config.binary, config.remote_binary_partial),
        timeout=config.binary_copy_timeout,
    )
    support.require(copied.returncode == 0, 'Worker binary copy failed')
    verify = remote_json(
        config,
        evidence,
        'remote-binary-identity',
        f'''set -o errexit -o nounset -o pipefail
test -f {config.remote_binary_partial} && test ! -L {config.remote_binary_partial}
actual="$(sha256sum {config.remote_binary_partial} | cut -d' ' -f1)"
test "$actual" = {binary_sha}
chmod 0755 {config.remote_binary_partial}
mv -T -- {config.remote_binary_partial} {config.remote_binary}
version="$({config.remote_binary} --output json version)"
python3 - "$actual" "$version" <<'PY'
import json, sys
print(json.dumps({{'sha256': sys.argv[1], 'version': json.loads(sys.argv[2])}}))
PY
''',
    )
    support.require(
        verify.get('sha256') == binary_sha, 'copied binary identity drifted'
    )
    proxy_sha = support.sha256_file(config.proxy_script)
    copied_proxy = evidence.command(
        'server-proxy-copy',
        config.scp_command(config.proxy_script, config.remote_proxy_script_partial),
        timeout=120,
    )
    support.require(copied_proxy.returncode == 0, 'server proxy copy failed')
    proxy_verify = remote_json(
        config,
        evidence,
        'remote-proxy-identity',
        f'''set -o errexit -o nounset -o pipefail
test -f {config.remote_proxy_script_partial} && test ! -L {config.remote_proxy_script_partial}
actual="$(sha256sum {config.remote_proxy_script_partial} | cut -d' ' -f1)"
test "$actual" = {proxy_sha}
chmod 0755 {config.remote_proxy_script_partial}
mv -T -- {config.remote_proxy_script_partial} {config.remote_proxy_script}
python3 -m py_compile {config.remote_proxy_script}
python3 - "$actual" <<'PY'
import json, sys
print(json.dumps({{'sha256': sys.argv[1]}}))
PY
''',
    )
    support.require(
        proxy_verify.get('sha256') == proxy_sha, 'copied proxy identity drifted'
    )


def start_isolated_docker(config: Config, evidence: support.Evidence) -> None:
    """Start a bridge-less daemon backed by the accepted Z100L image cache."""
    script = f'''set -o errexit -o nounset -o pipefail
umask 077
test ! -e {config.remote_docker_socket} && test ! -L {config.remote_docker_socket}
nohup dockerd \
  --host=unix://{config.remote_docker_socket} \
  --data-root={config.remote_docker_data} \
  --exec-root={config.remote_docker_exec} \
  --pidfile={config.remote_docker_pid} \
  --storage-driver=overlay2 \
  --bridge=none \
  --iptables=false \
  --ip-forward=false \
  --ip-masq=false \
  --selinux-enabled=true \
  --log-level=info \
  > {config.remote_root}/dockerd.stdout 2> {config.remote_root}/dockerd.stderr < /dev/null &
for _ in $(seq 1 120); do
  if docker --host unix://{config.remote_docker_socket} info >/dev/null 2>&1; then
    test -z "$(docker --host unix://{config.remote_docker_socket} ps -aq)"
    test "$(docker --host unix://{config.remote_docker_socket} image inspect {config.runner_image} --format '{{{{.Id}}}}|{{{{.Architecture}}}}|{{{{.Os}}}}')" = '{config.runner_image}|amd64|linux'
    test "$(docker --host unix://{config.remote_docker_socket} image inspect {config.runner_tag} --format '{{{{.Id}}}}|{{{{.Architecture}}}}|{{{{.Os}}}}')" = '{config.runner_image}|amd64|linux'
    docker --host unix://{config.remote_docker_socket} info --format '{{{{json .}}}}'
    exit 0
  fi
  sleep 1
done
tail -n 100 {config.remote_root}/dockerd.stderr >&2 || true
exit 1
'''
    remote_json(config, evidence, 'isolated-docker-start', script, timeout=180)


def verify_runner(config: Config, evidence: support.Evidence) -> None:
    """Verify the accepted local image without contacting a registry."""
    script = f'''set -o errexit -o nounset -o pipefail
printf 'runner_cache=verified-local-only\n' >&2
docker --host unix://{config.remote_docker_socket} image inspect {config.runner_image}
'''
    inspected = remote_json(
        config, evidence, 'runner-cache-inspect', script, timeout=300
    )
    support.require(
        isinstance(inspected, list) and len(inspected) == 1, 'Runner inspect malformed'
    )
    item = inspected[0]
    support.require(item.get('Architecture') == 'amd64', 'Runner architecture drifted')
    support.require(item.get('Os') == 'linux', 'Runner operating system drifted')
    support.require(item.get('Id') == config.runner_image, 'Runner image ID drifted')
    support.require(
        item.get('Size') == config.runner_size_bytes, 'Runner expanded size drifted'
    )
    support.require(
        config.runner_tag in (item.get('RepoTags') or []), 'Runner tag drifted'
    )


def start_server_proxy(config: Config, evidence: support.Evidence) -> None:
    """Expose the SSH Unix forward only on the Hygon loopback interface."""
    script = f'''set -o errexit -o nounset -o pipefail
test ! -e {config.remote_proxy_pid} && test ! -L {config.remote_proxy_pid}
test -z "$(ss -lnt "sport = :{config.remote_server_port}" | tail -n +2)"
nohup python3 {config.remote_proxy_script} \
  --listen-port {config.remote_server_port} \
  --unix-socket {config.remote_server_socket} \
  > {config.remote_proxy_stdout} 2> {config.remote_proxy_stderr} < /dev/null &
printf '%s\n' "$!" > {config.remote_proxy_pid}
for _ in $(seq 1 60); do
  pid="$(cat {config.remote_proxy_pid})"
  kill -0 "$pid" 2>/dev/null || {{ tail -n 100 {config.remote_proxy_stderr} >&2; exit 1; }}
  health="$(curl --silent --output /dev/null --write-out '%{{http_code}}' --max-time 3 {config.remote_server_url}healthz || true)"
  if [ "$health" = 200 ]; then
    python3 - "$pid" {config.remote_server_port} "$health" <<'PY'
import json
import os
import sys

pid = int(sys.argv[1])
port = int(sys.argv[2])
health = int(sys.argv[3])
listeners = []
with open('/proc/net/tcp', encoding='utf-8') as stream:
    next(stream)
    for line in stream:
        fields = line.split()
        address, port_hex = fields[1].split(':')
        if int(port_hex, 16) == port and fields[3] == '0A':
            listeners.append((address, fields[9]))
if len(listeners) != 1 or listeners[0][0] != '0100007F':
    raise SystemExit('proxy is not a single IPv4 loopback listener')
inode = listeners[0][1]
owned = any(
    os.readlink(f'/proc/{{pid}}/fd/{{name}}') == f'socket:[{{inode}}]'
    for name in os.listdir(f'/proc/{{pid}}/fd')
    if os.path.islink(f'/proc/{{pid}}/fd/{{name}}')
)
if not owned:
    raise SystemExit('proxy listener is not owned by the recorded PID')
print(json.dumps({{'pid': pid, 'health': health, 'listen': '127.0.0.1', 'port': port}}))
PY
    exit 0
  fi
  sleep 1
done
tail -n 100 {config.remote_proxy_stderr} >&2 || true
exit 1
'''
    started = remote_json(config, evidence, 'server-proxy-start', script, timeout=120)
    support.require(started.get('health') == 200, 'server proxy health failed')
    support.require(
        started.get('listen') == '127.0.0.1', 'server proxy escaped loopback'
    )
    support.require(
        started.get('port') == config.remote_server_port, 'server proxy port drifted'
    )


def start_worker(config: Config, evidence: support.Evidence) -> None:
    """Start the exact Worker argv and require all three local endpoints."""
    command = shlex.join(worker_command(config))
    script = f'''set -o errexit -o nounset -o pipefail
test "$(stat -c '%a:%U:%h' {config.remote_token_file})" = '600:root:1'
nohup env RUST_BACKTRACE=1 {command} \
  > {config.remote_worker_stdout} 2> {config.remote_worker_stderr} < /dev/null &
printf '%s\n' "$!" > {config.remote_worker_pid}
for _ in $(seq 1 180); do
  pid="$(cat {config.remote_worker_pid})"
  kill -0 "$pid" 2>/dev/null || {{ tail -n 100 {config.remote_worker_stderr} >&2; exit 1; }}
  health="$(curl --silent --output /dev/null --write-out '%{{http_code}}' --max-time 3 http://{config.worker_ip}:{config.worker_port}/healthz || true)"
  ready="$(curl --silent --output /dev/null --write-out '%{{http_code}}' --max-time 3 http://{config.worker_ip}:{config.worker_port}/readyz || true)"
  metrics="$(curl --silent --output /dev/null --write-out '%{{http_code}}' --max-time 3 http://{config.worker_ip}:{config.metrics_port}/metrics || true)"
  if [ "$health:$ready:$metrics" = '200:200:200' ]; then
    printf '{{"pid":%s,"health":200,"ready":200,"metrics":200}}\n' "$pid"
    exit 0
  fi
  sleep 1
done
tail -n 100 {config.remote_worker_stderr} >&2 || true
exit 1
'''
    remote_json(config, evidence, 'worker-start', script, timeout=240)


def validate_worker(
    config: Config, evidence: support.Evidence, cluster_id: int
) -> Dict[str, Any]:
    """Require Server authority and the real DTK inventory before scheduling."""
    worker = wait_named_item(config, 'workers', config.worker_name, 180)
    support.require(worker.get('cluster_id') == cluster_id, 'Worker Cluster drifted')
    support.require(worker.get('ip') == config.worker_ip, 'Worker IP drifted')
    support.require(
        worker.get('ifname') == config.worker_ifname, 'Worker interface drifted'
    )
    support.require(worker.get('port') == config.worker_port, 'Worker port drifted')
    support.require(
        worker.get('metrics_port') == config.metrics_port, 'metrics port drifted'
    )
    support.require(worker.get('state') == 'ready', 'Worker is not ready')
    labels = worker.get('labels') or {}
    support.require(
        labels.get('implementation') == 'rust', 'Worker implementation drifted'
    )
    devices = (worker.get('status') or {}).get('gpu_devices') or []
    evidence.json('worker-observed.json', worker)
    matches = [
        device
        for device in devices
        if device.get('type') == config.accelerator_backend
        and device.get('index') == config.accelerator_index
        and device.get('uuid') == config.accelerator_stable_id
    ]
    support.require(
        len(matches) == 1, 'Server does not expose the frozen DCU0 identity'
    )
    graphics_version = matches[0].get('compute_capability')
    support.require(
        graphics_version == 'gfx906',
        f'Worker reported graphics version {graphics_version!r}; expected gfx906',
    )
    evidence.json('worker-ready.json', worker)
    return worker


def create_model(
    config: Config, evidence: support.Evidence, cluster_id: int
) -> Dict[str, Any]:
    """Create one local-path chat Model explicitly assigned to DTK device zero."""
    request = {
        'cluster_id': cluster_id,
        'name': config.model_name,
        'source': 'local_path',
        'local_path': str(config.model_path),
        'replicas': 1,
        'backend': 'vLLM',
        'image_name': config.runner_image,
        'worker_selector': {'worker-name': config.worker_name},
        'gpu_selector': {
            'gpu_ids': [f'{config.worker_name}:{config.accelerator_backend}:0'],
            'gpus_per_replica': 1,
        },
        'backend_parameters': [
            '--tensor-parallel-size=1',
            '--max-model-len=2048',
            '--gpu-memory-utilization=0.5',
            '--dtype=bfloat16',
            '--enforce-eager',
        ],
        'distributed_inference_across_workers': False,
        'enable_model_route': True,
    }
    code, model = support.api_json(
        'POST', f'{config.server_url}v2/models', config.api_key_file, request
    )
    evidence.json('model-create-request.json', request)
    evidence.json('model-create-response.json', model)
    support.require(
        code in (200, 201) and isinstance(model, dict), 'Model create failed'
    )
    support.require(model.get('name') == config.model_name, 'Model name drifted')
    support.require(model.get('cluster_id') == cluster_id, 'Model Cluster drifted')
    support.require(
        model.get('image_name') == config.runner_image, 'Model image drifted'
    )
    return model


def wait_instance(
    config: Config, evidence: support.Evidence, model_id: int, worker_id: int
) -> Tuple[Dict[str, Any], List[str]]:
    """Observe the Worker-owned lifecycle until the unique Instance is running."""
    transitions: List[str] = []
    last_state = ''
    deadline = time.monotonic() + 1800
    instance: Optional[Dict[str, Any]] = None
    while time.monotonic() < deadline:
        matches = [
            value
            for value in server_items(config, 'model-instances')
            if value.get('model_id') == model_id
        ]
        support.require(len(matches) <= 1, 'ModelInstance identity is ambiguous')
        if matches:
            instance = matches[0]
            state = str(instance.get('state', '')).lower()
            if state and state != last_state:
                transitions.append(state)
                last_state = state
            if state == 'error':
                raise support.GateError(
                    f'ModelInstance entered error: {instance.get("state_message")}'
                )
            if state == 'running':
                break
        time.sleep(1)
    else:
        raise support.GateError('ModelInstance did not become running')
    support.require(instance is not None, 'ModelInstance is unavailable')
    support.require(instance.get('worker_id') == worker_id, 'Instance Worker drifted')
    support.require(instance.get('gpu_indexes') == [0], 'Instance did not select DCU0')
    support.require(instance.get('gpu_type') == 'dtk', 'Instance backend drifted')
    evidence.json('model-instance-running.json', instance)
    return instance, transitions


def validate_container(
    config: Config,
    evidence: support.Evidence,
    instance_id: int,
    worker_uuid: str,
) -> Dict[str, Any]:
    """Prove the isolated container contains only the selected live DTK device."""
    script = f'''set -o errexit -o nounset -o pipefail
socket=unix://{config.remote_docker_socket}
ids="$(docker --host "$socket" ps -q --no-trunc \
  --filter 'label=io.gpustack.worker-uuid={worker_uuid}' \
  --filter 'label=io.gpustack.model-instance-id={instance_id}')"
test "$(printf '%s\n' "$ids" | sed '/^$/d' | wc -l)" = 1
docker --host "$socket" inspect "$ids"
'''
    inspected = remote_json(config, evidence, 'managed-container-inspect', script, 180)
    support.require(
        isinstance(inspected, list) and len(inspected) == 1,
        'container inspect malformed',
    )
    container = inspected[0]
    labels = container.get('Config', {}).get('Labels') or {}
    host = container.get('HostConfig') or {}
    support.require(
        container.get('Config', {}).get('Image') == config.runner_image,
        'container image drifted',
    )
    support.require(host.get('Privileged') is False, 'container is privileged')
    support.require(host.get('NetworkMode') == 'host', 'container network drifted')
    support.require(
        not (host.get('DeviceRequests') or []), 'DTK container has DeviceRequests'
    )
    devices = host.get('Devices') or []
    paths = sorted(item.get('PathOnHost') for item in devices)
    support.require(len(paths) == 4, f'DTK device mapping count drifted: {paths}')
    support.require(
        '/dev/kfd' in paths and '/dev/mkfd' in paths, 'common DTK devices missing'
    )
    support.require(
        sum(path.startswith('/dev/dri/card') for path in paths if isinstance(path, str))
        == 1,
        'DTK card mapping is not singular',
    )
    support.require(
        sum(
            path.startswith('/dev/dri/renderD')
            for path in paths
            if isinstance(path, str)
        )
        == 1,
        'DTK render mapping is not singular',
    )
    mounts = container.get('Mounts') or []
    driver_mounts = [item for item in mounts if item.get('Destination') == '/opt/hyhal']
    support.require(
        len(driver_mounts) == 1
        and driver_mounts[0].get('Source') == '/usr/local/hyhal'
        and driver_mounts[0].get('RW') is False,
        'HYHAL mount drifted',
    )
    environment = container.get('Config', {}).get('Env') or []
    support.require(
        'HYGON_VISIBLE_DEVICES=void' in environment, 'DTK visibility guard missing'
    )
    support.require(
        'VLLM_ROCM_USE_SKINNY_GEMM=0' in environment,
        'Z100L skinny GEMM compatibility guard missing',
    )
    support.require(
        'VLLM_DCU_BF16=1' in environment,
        'Z100L BF16 compatibility guard missing',
    )
    support.require(
        not any(
            value.startswith('VLLM_GFX906_ATTN_EAGER_FALLBACK=')
            for value in environment
        ),
        'Z100L attention eager fallback must remain disabled',
    )
    security = host.get('SecurityOpt') or []
    for option in ('no-new-privileges:true', 'seccomp=unconfined', 'label=disable'):
        support.require(
            option in security, f'container security option missing: {option}'
        )
    support.require(
        labels.get('io.gpustack.schema-version') == '3', 'container schema is not v3'
    )
    support.require(
        labels.get('io.gpustack.model-instance-id') == str(instance_id),
        'container instance label drifted',
    )
    manifest = remote_json(
        config,
        evidence,
        'managed-workload-manifest',
        f'''set -o errexit -o nounset -o pipefail
cat {config.remote_worker_data}/managed/manifests/{instance_id}.json
''',
    )
    validate_managed_manifest(config, manifest, instance_id, worker_uuid)
    evidence.json('managed-container-validated.json', container)
    return container


def validate_managed_manifest(
    config: Config,
    manifest: Any,
    instance_id: int,
    worker_uuid: str,
) -> None:
    """Validate the recovery envelope and its nested workload specification."""
    support.require(isinstance(manifest, dict), 'Managed manifest is not an object')
    support.require(
        manifest.get('schema_version') == 1, 'Managed manifest schema drifted'
    )
    support.require(
        manifest.get('instance_id') == instance_id, 'Managed manifest instance drifted'
    )
    support.require(
        manifest.get('worker_uuid') == worker_uuid, 'Managed manifest Worker drifted'
    )
    spec = manifest.get('spec')
    support.require(isinstance(spec, dict), 'Managed workload spec is unavailable')
    support.require(spec.get('schema_version') == 3, 'workload schema drifted')
    support.require(spec.get('mode') == 'managed', 'workload mode drifted')
    support.require(
        spec.get('deployment_id') == str(instance_id), 'workload instance drifted'
    )
    support.require(
        spec.get('accelerator_backend') == 'dtk', 'manifest backend drifted'
    )
    support.require(
        spec.get('gpus') == [{'uuid': config.accelerator_stable_id, 'host_index': 0}],
        'manifest selected device drifted',
    )
    support.require(
        spec.get('resolved_image_digest') == config.runner_image,
        'manifest image drifted',
    )


def chat_request(
    url: str,
    token: str,
    model: str,
    prompt: str,
    destination: Optional[str] = None,
) -> Tuple[int, Any]:
    """Send one frozen natural prompt through an authenticated route."""
    body = {
        'model': model,
        'messages': [{'role': 'user', 'content': prompt}],
        'temperature': 0,
        'max_tokens': 16,
        'seed': 368,
    }
    headers = {'Authorization': f'Bearer {token}', 'Accept': 'application/json'}
    if destination is not None:
        headers['X-GPUStack-Model-Instance'] = destination
    data = json.dumps(body).encode('utf-8')
    request = urllib.request.Request(
        url,
        data=data,
        method='POST',
        headers={**headers, 'Content-Type': 'application/json'},
    )
    try:
        with urllib.request.urlopen(request, timeout=180) as response:
            payload = response.read(4 * 1024 * 1024)
            return response.status, json.loads(payload)
    except urllib.error.HTTPError as error:
        payload = error.read(1024 * 1024)
        return error.code, json.loads(payload or b'null')


def validate_chat(value: Any, expected_content: str) -> None:
    """Require one exact OpenAI-compatible natural answer."""
    support.require(isinstance(value, dict), 'chat response is not an object')
    choices = value.get('choices')
    support.require(
        isinstance(choices, list) and len(choices) == 1, 'chat choice count drifted'
    )
    message = choices[0].get('message') if isinstance(choices[0], dict) else None
    content = message.get('content') if isinstance(message, dict) else None
    support.require(isinstance(content, str), 'chat content is unavailable')
    support.require(
        content.strip() == expected_content,
        'chat content does not match the frozen natural answer',
    )


def inference_gates(
    config: Config,
    evidence: support.Evidence,
    cluster_token: str,
    model_id: int,
    instance_id: int,
    container_id: str,
) -> None:
    """Validate Server routing, direct Worker routing, logs, and idempotency."""
    operator_token = config.api_key_file.read_text(encoding='utf-8').strip()
    destination = f'model-{model_id}-{instance_id}.static'
    for case_id, prompt, expected_content in NATURAL_CHAT_CASES:
        code, server_value = chat_request(
            f'{config.server_url}v1/chat/completions',
            operator_token,
            config.model_name,
            prompt,
        )
        support.require(code == 200, f'Server {case_id} chat returned HTTP {code}')
        validate_chat(server_value, expected_content)
        evidence.json(f'server-chat-{case_id}.json', server_value)

        code, direct_value = chat_request(
            f'http://{config.worker_ip}:{config.worker_port}/v1/chat/completions',
            cluster_token,
            config.model_name,
            prompt,
            destination,
        )
        support.require(
            code == 200, f'Worker direct {case_id} chat returned HTTP {code}'
        )
        validate_chat(direct_value, expected_content)
        evidence.json(f'worker-direct-chat-{case_id}.json', direct_value)
    logs = evidence_remote(
        config,
        evidence,
        'managed-container-logs',
        f'''set -o errexit -o nounset -o pipefail
docker --host unix://{config.remote_docker_socket} logs --tail 500 {shlex.quote(container_id)}
''',
        timeout=180,
    )
    support.require(
        bool(logs.stdout.strip() or logs.stderr.strip()), 'container logs are empty'
    )
    for attempt in range(1, 4):
        for case_id, prompt, expected_content in NATURAL_CHAT_CASES:
            code, value = chat_request(
                f'{config.server_url}v1/chat/completions',
                operator_token,
                config.model_name,
                prompt,
            )
            support.require(
                code == 200,
                f'repeated {case_id} chat returned HTTP {code}',
            )
            validate_chat(value, expected_content)
            evidence.json(f'repeated-chat-{attempt}-{case_id}.json', value)
        current = remote_json(
            config,
            evidence,
            f'container-idempotency-{attempt}',
            f'''set -o errexit -o nounset -o pipefail
docker --host unix://{config.remote_docker_socket} inspect {shlex.quote(container_id)}
''',
        )
        support.require(current[0].get('Id') == container_id, 'container ID changed')
        support.require(current[0].get('RestartCount') == 0, 'container restarted')


def remote_identity(config: Config, evidence: support.Evidence) -> Dict[str, Any]:
    """Read the persisted non-secret Worker authority record."""
    identity = remote_json(
        config,
        evidence,
        'worker-identity',
        f'''set -o errexit -o nounset -o pipefail
cat {config.remote_worker_data}/managed/worker-identity.json
''',
    )
    worker_uuid = identity.get('worker_uuid')
    support.require(
        isinstance(worker_uuid, str) and re.fullmatch(r'[0-9a-f-]{36}', worker_uuid),
        'Worker UUID is invalid',
    )
    return identity


def delete_exact_resource(
    config: Config,
    evidence: support.Evidence,
    resource: str,
    resource_id: int,
    expected_name: str,
) -> None:
    """Delete one Server object only after its ID and name both match state."""
    code, current = support.api_json(
        'GET', f'{config.server_url}v2/{resource}/{resource_id}', config.api_key_file
    )
    if code == 404:
        return
    support.require(code == 200 and isinstance(current, dict), f'{resource} GET failed')
    support.require(current.get('name') == expected_name, f'{resource} name conflicts')
    evidence.json(f'{resource}-{resource_id}-before-delete.json', current)
    code, response = support.api_json(
        'DELETE', f'{config.server_url}v2/{resource}/{resource_id}', config.api_key_file
    )
    support.require(code in (200, 204), f'{resource} delete returned HTTP {code}')
    if response is not None:
        evidence.json(f'{resource}-{resource_id}-delete.json', response)


def capture_remote_runtime_diagnostics(
    config: Config, evidence: support.Evidence
) -> None:
    """Preserve bounded Worker and container logs before authoritative deletion."""
    script = f'''set -o errexit -o nounset -o pipefail
printf 'captured_at=%s\n' "$(date --iso-8601=seconds)"
for path in {config.remote_worker_stderr} {config.remote_root}/dockerd.stderr; do
  if [ -f "$path" ] && [ ! -L "$path" ]; then
    printf '\n===== file %s =====\n' "$path"
    tail -c 4194304 "$path"
  fi
done
if [ -d {config.remote_worker_logs}/serve ] && [ ! -L {config.remote_worker_logs}/serve ]; then
  find {config.remote_worker_logs}/serve -maxdepth 1 -type f -name '*.log' -print0 | sort -z | \
  while IFS= read -r -d '' path; do
    printf '\n===== serve log %s =====\n' "$path"
    tail -c 4194304 "$path"
  done
fi
if [ -S {config.remote_docker_socket} ]; then
  for container_id in $(docker --host unix://{config.remote_docker_socket} ps -aq); do
    docker --host unix://{config.remote_docker_socket} inspect "$container_id" \
      --format 'container_id={{{{.Id}}}} name={{{{.Name}}}} image={{{{.Image}}}} state={{{{.State.Status}}}} exit_code={{{{.State.ExitCode}}}} oom_killed={{{{.State.OOMKilled}}}}'
    printf '\n===== container log %s =====\n' "$container_id"
    docker --host unix://{config.remote_docker_socket} logs --tail 4000 "$container_id" 2>&1 || true
  done
  docker --host unix://{config.remote_docker_socket} image inspect {config.runner_image} \
    --format 'runner_id={{{{.Id}}}} runner_size={{{{.Size}}}} runner_digests={{{{json .RepoDigests}}}}'
fi
'''
    evidence_remote_direct(
        config, evidence, 'remote-runtime-diagnostics', script, timeout=300
    )


def stop_remote_runtime(config: Config, evidence: support.Evidence) -> None:
    """Stop only exact PIDs and containers before tunnel validation and API deletion."""
    script = f'''set -o errexit -o nounset -o pipefail
stop_exact() {{
  pidfile="$1"
  marker="$2"
  if [ ! -f "$pidfile" ]; then return 0; fi
  pid="$(cat "$pidfile")"
  case "$pid" in (*[!0-9]*|'') exit 21;; esac
  if [ -d "/proc/$pid" ]; then
    cmd="$(tr '\0' ' ' < "/proc/$pid/cmdline")"
    case "$cmd" in (*"$marker"*) ;; (*) exit 22;; esac
    kill -TERM "$pid"
    for _ in $(seq 1 120); do
      [ ! -d "/proc/$pid" ] && break
      sleep 1
    done
    if [ -d "/proc/$pid" ]; then
      kill -KILL "$pid"
    fi
  fi
}}
stop_exact {config.remote_worker_pid} {shlex.quote(config.worker_name)}
if [ -S {config.remote_docker_socket} ]; then
  ids="$(docker --host unix://{config.remote_docker_socket} ps -aq \
    --filter 'label=io.gpustack.worker-uuid')"
  if [ -n "$ids" ]; then
    test "$(printf '%s\n' "$ids" | wc -l)" = 1
    docker --host unix://{config.remote_docker_socket} rm --force $ids
  fi
fi
stop_exact {config.remote_docker_pid} {shlex.quote(str(config.remote_docker_data))}
stop_exact {config.remote_proxy_pid} {shlex.quote(str(config.remote_proxy_script))}
printf 'remote_runtime_stopped=true\n'
'''
    evidence_remote_direct(config, evidence, 'remote-runtime-stop', script, timeout=300)


def remove_remote_trees(config: Config, evidence: support.Evidence) -> None:
    """Unmount Docker's exact stale netns and remove the three reserved roots."""
    script = f'''set -o errexit -o nounset -o pipefail
python3 - <<'PY'
import os
import shutil
import stat
import subprocess
from pathlib import Path

targets = [
    (Path({str(config.remote_root)!r}), Path('/data/gpustack-rust-worker')),
    (Path({str(config.remote_run_root)!r}), Path('/run')),
    (Path({str(config.remote_evidence)!r}), Path('/data/gpustack-rust-worker/evidence')),
]
namespace_mount = Path({str(config.remote_docker_exec / 'netns/default')!r})
for target, parent in targets:
    if not target.exists() and not target.is_symlink():
        continue
    if target.is_symlink() or target.resolve() != target:
        raise SystemExit(f'unsafe cleanup target: {{target}}')
    if target.parent != parent or target == parent:
        raise SystemExit(f'cleanup target escaped reserved parent: {{target}}')
    if target.stat().st_uid != 0 or not target.is_dir():
        raise SystemExit(f'cleanup target identity drifted: {{target}}')

def mount_entries():
    entries = []
    for line in Path('/proc/self/mountinfo').read_text(encoding='utf-8').splitlines():
        parts = line.split()
        if len(parts) < 10 or '-' not in parts:
            continue
        mount_point = parts[4]
        for escaped, value in (
            ('\\\\040', ' '),
            ('\\\\011', '\\t'),
            ('\\\\012', '\\n'),
            ('\\\\134', '\\\\'),
        ):
            mount_point = mount_point.replace(escaped, value)
        path = Path(mount_point)
        if any(path == target or target in path.parents for target, _ in targets):
            entries.append((path, parts, parts.index('-')))
    return entries

mounts = mount_entries()
unexpected = [str(path) for path, _, _ in mounts if path != namespace_mount]
if unexpected:
    raise SystemExit(f'cleanup target contains an unexpected mount: {{unexpected}}')
if len(mounts) > 1:
    raise SystemExit('cleanup namespace mount is ambiguous')
if mounts:
    path, parts, separator = mounts[0]
    info = path.lstat()
    if (
        path.is_symlink()
        or not stat.S_ISREG(info.st_mode)
        or info.st_uid != 0
        or not parts[3].startswith('net:[')
        or parts[separator + 1] != 'nsfs'
        or parts[separator + 2] != 'nsfs'
    ):
        raise SystemExit('cleanup namespace mount identity drifted')
    result = subprocess.run(
        ['umount', '--', str(namespace_mount)],
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
        check=False,
    )
    if result.returncode != 0:
        raise SystemExit(f'normal namespace unmount failed: {{result.stderr[-1000:]}}')
    if mount_entries():
        raise SystemExit('cleanup namespace mount survived normal unmount')
    print(f'namespace_mount_removed={{namespace_mount}}')

for target, _ in targets:
    if not target.exists() and not target.is_symlink():
        continue
    shutil.rmtree(target)
print('remote_trees_removed=true')
PY
'''
    evidence_remote(config, evidence, 'remote-tree-remove', script, timeout=600)


def resolve_cleanup_worker_id(
    config: Config, state: Dict[str, Any], evidence: support.Evidence
) -> Optional[int]:
    """Recover the exact Worker ID when registration outran state persistence."""
    worker = named_item(config, 'workers', config.worker_name)
    worker_id = state.get('worker_id')
    if isinstance(worker_id, int):
        if worker is not None:
            support.require(worker.get('id') == worker_id, 'Worker ID conflicts')
        return worker_id
    if worker is None:
        return None

    cluster_id = state.get('cluster_id')
    labels = worker.get('labels') or {}
    support.require(isinstance(cluster_id, int), 'Worker Cluster state is absent')
    support.require(worker.get('cluster_id') == cluster_id, 'Worker Cluster conflicts')
    support.require(
        worker.get('hostname') == config.hygon_hostname, 'Worker host conflicts'
    )
    support.require(worker.get('ip') == config.worker_ip, 'Worker IP conflicts')
    support.require(
        worker.get('ifname') == config.worker_ifname, 'Worker interface conflicts'
    )
    support.require(worker.get('port') == config.worker_port, 'Worker port conflicts')
    support.require(
        worker.get('metrics_port') == config.metrics_port,
        'Worker metrics port conflicts',
    )
    support.require(labels.get('implementation') == 'rust', 'Worker label conflicts')
    recovered_id = worker.get('id')
    support.require(isinstance(recovered_id, int), 'Worker ID is invalid')
    evidence.json('worker-recovered-for-cleanup.json', worker)
    return recovered_id


def cleanup(
    config: Config,
    preflight: Path,
    preflight_sha: str,
    formal: Path,
    cleanup_path: Path,
) -> bool:
    """Converge the unique Server and Hygon resources to zero residue."""
    support.verify_manifest(preflight, preflight_sha)
    evidence = support.Evidence(cleanup_path)
    state_path = formal / 'runtime-state.json'
    state = (
        json.loads(state_path.read_text(encoding='utf-8'))
        if state_path.is_file()
        else {}
    )
    status = 'FAIL'
    failed_step = 'initialization'
    ssh_master_opened = False
    try:
        failed_step = 'capture_remote_diagnostics'
        capture_remote_runtime_diagnostics(config, evidence)
        failed_step = 'stop_remote_runtime'
        stop_remote_runtime(config, evidence)
        model_id = state.get('model_id')
        if isinstance(model_id, int):
            failed_step = 'delete_model'
            delete_exact_resource(
                config, evidence, 'models', model_id, config.model_name
            )
        failed_step = 'wait_model_absent'
        deadline = time.monotonic() + 180
        while time.monotonic() < deadline and named_item(
            config, 'models', config.model_name
        ):
            time.sleep(1)
        support.require(
            named_item(config, 'models', config.model_name) is None, 'Model remains'
        )
        failed_step = 'ssh_master'
        support.ensure_ssh_master(config, evidence, 'cleanup-ssh-master')
        ssh_master_opened = True
        worker_id = resolve_cleanup_worker_id(config, state, evidence)
        if isinstance(worker_id, int):
            failed_step = 'delete_model_files'
            files = [
                item
                for item in server_items(config, 'model-files')
                if item.get('worker_id') == worker_id
            ]
            evidence.json('model-files-before-delete.json', files)
            for item in files:
                support.require(
                    item.get('local_path') == str(config.model_path),
                    'foreign ModelFile found',
                )
                file_id = item.get('id')
                support.require(isinstance(file_id, int), 'ModelFile ID is invalid')
                code, _ = support.api_json(
                    'DELETE',
                    f'{config.server_url}v2/model-files/{file_id}?cleanup=false',
                    config.api_key_file,
                )
                support.require(
                    code in (200, 204, 405), f'ModelFile delete returned HTTP {code}'
                )
            failed_step = 'delete_worker'
            delete_exact_resource(
                config, evidence, 'workers', worker_id, config.worker_name
            )
        cluster_id = state.get('cluster_id')
        if isinstance(cluster_id, int):
            failed_step = 'delete_cluster'
            delete_exact_resource(
                config, evidence, 'clusters', cluster_id, config.cluster_name
            )
        failed_step = 'remove_remote_trees'
        remove_remote_trees(config, evidence)
        failed_step = 'verify_absent'
        assert_targets_absent(config)
        status = 'PASS'
    except Exception as error:
        evidence.text('failure.txt', f'{type(error).__name__}: {error}\n')
    finally:
        if ssh_master_opened:
            try:
                support.close_ssh_master(config, evidence, 'cleanup-ssh-master-close')
            except Exception as error:
                status = 'FAIL'
                failed_step = 'ssh_master_close'
                evidence.text(
                    'ssh-master-close-failure.txt',
                    f'{type(error).__name__}: {error}\n',
                )
        evidence.text(
            'result.txt',
            f'status={status}\nstage={CLEANUP_STAGE}\nfailed_step={"none" if status == "PASS" else failed_step}\n',
        )
        try:
            manifest_sha = evidence.seal()
            print(f'cleanup_evidence={cleanup_path}')
            print(f'cleanup_manifest_sha256={manifest_sha}')
        except Exception as error:
            print(f'cleanup evidence sealing failed: {error}', file=sys.stderr)
            return False
    return status == 'PASS'


def execute(args: argparse.Namespace) -> int:  # noqa: C901
    """Run the single authorized Managed vLLM window and always clean up."""
    config = Config()
    preflight = Path(args.preflight)
    formal_path = Path(args.evidence)
    cleanup_path = Path(args.cleanup_evidence)
    support.verify_manifest(preflight, args.preflight_sha)
    binary_sha = validate_repo(config, args.expected_head, preflight)
    support.validate_authorization(
        Path(args.authorization),
        args.expected_head,
        args.preflight_sha,
        config.authorization_stage,
    )
    support.require(not cleanup_path.exists(), 'cleanup evidence path is occupied')
    evidence = support.Evidence(formal_path)
    state: Dict[str, Any] = {'smoke_passed': False, 'cleanup_passed': False}
    write_state(evidence, state)
    phase = 'revalidate'
    reason = 'executor incomplete'
    cluster_token = ''
    cleanup_passed = False
    try:
        assert_targets_absent(config)
        phase = 'ssh_stability'
        support.ensure_ssh_master(config, evidence, 'formal-ssh-master')
        require_stable_remote_session(config, evidence)
        remote_pre_mutation_gate(config, evidence)
        phase = 'create_cluster'
        cluster_id, cluster_token = create_cluster(config, evidence)
        state['cluster_id'] = cluster_id
        write_state(evidence, state)
        phase = 'prepare_remote'
        prepare_remote(config, evidence, binary_sha)
        install_remote_secret(config, cluster_token)
        evidence.text('registration-token-install.txt', 'installed=true\nmode=0600\n')
        phase = 'isolated_docker'
        start_isolated_docker(config, evidence)
        phase = 'runner_cache_verify'
        verify_runner(config, evidence)
        phase = 'server_proxy'
        start_server_proxy(config, evidence)
        phase = 'start_worker'
        start_worker(config, evidence)
        worker = validate_worker(config, evidence, cluster_id)
        worker_id = worker.get('id')
        support.require(isinstance(worker_id, int), 'Worker ID is invalid')
        state['worker_id'] = worker_id
        identity = remote_identity(config, evidence)
        support.require(
            identity.get('worker_id') == worker_id, 'persisted Worker ID drifted'
        )
        state['worker_uuid'] = identity['worker_uuid']
        write_state(evidence, state)
        phase = 'create_model'
        watch = ModelInstanceWatch(config)
        watch.start()
        try:
            model = create_model(config, evidence, cluster_id)
            model_id = model.get('id')
            support.require(isinstance(model_id, int), 'Model ID is invalid')
            state['model_id'] = model_id
            write_state(evidence, state)
            phase = 'wait_instance'
            instance, poll_states = wait_instance(config, evidence, model_id, worker_id)
        finally:
            watch.stop()
        support.require(
            watch.error is None, f'ModelInstance watch failed: {watch.error}'
        )
        watch_states = watch.states(model_id)
        require_state_sequence(watch_states)
        evidence.json(
            'model-instance-transitions.json',
            {'watch': watch_states, 'poll': poll_states},
        )
        instance_id = instance.get('id')
        support.require(isinstance(instance_id, int), 'ModelInstance ID is invalid')
        state['instance_id'] = instance_id
        write_state(evidence, state)
        phase = 'validate_container'
        container = validate_container(
            config, evidence, instance_id, state['worker_uuid']
        )
        container_id = container.get('Id')
        support.require(isinstance(container_id, str), 'container ID is invalid')
        state['container_id'] = container_id
        write_state(evidence, state)
        phase = 'inference'
        inference_gates(
            config,
            evidence,
            cluster_token,
            model_id,
            instance_id,
            container_id,
        )
        state['smoke_passed'] = True
        write_state(evidence, state)
        reason = 'formal gates passed'
    except Exception as error:
        reason = f'{type(error).__name__}: {error}'
        evidence.text('failure.txt', reason + '\n')
    finally:
        cluster_token = ''
        cleanup_passed = cleanup(
            config, preflight, args.preflight_sha, formal_path, cleanup_path
        )
        state['cleanup_passed'] = cleanup_passed
        write_state(evidence, state)
        status = 'PASS' if state['smoke_passed'] and cleanup_passed else 'FAIL'
        evidence.text(
            'result.txt',
            f'status={status}\nstage={FORMAL_STAGE}\nphase={phase}\nreason={reason}\n',
        )
        try:
            manifest_sha = evidence.seal()
            print(f'formal_evidence={formal_path}')
            print(f'formal_manifest_sha256={manifest_sha}')
        except Exception as error:
            print(f'formal evidence sealing failed: {error}', file=sys.stderr)
            return 1
    return 0 if state['smoke_passed'] and cleanup_passed else 1


def cleanup_command(args: argparse.Namespace) -> int:
    """Run the same idempotent cleanup as the executor or watchdog."""
    return (
        0
        if cleanup(
            Config(),
            Path(args.preflight),
            args.preflight_sha,
            Path(args.formal_evidence),
            Path(args.evidence),
        )
        else 1
    )


def main_docker_snapshot(config: Config) -> str:
    """Return the deterministic main-daemon inventory used by post-audit."""
    support.require_ssh_master(config)
    result = support.remote(
        config,
        '''set -o errexit -o nounset -o pipefail
printf '[containers]\n'
docker ps -a --no-trunc --format '{{json .}}' | sort
printf '[images]\n'
docker image ls --no-trunc --digests --format '{{json .}}' | sort
''',
        timeout=120,
    )
    support.require(result.returncode == 0, 'main Docker snapshot failed')
    return support.canonicalize_docker_snapshot(result.stdout)


def post_audit(args: argparse.Namespace) -> int:
    """Independently prove Server, host, DCUs, and main Docker returned to baseline."""
    config = Config()
    preflight = Path(args.preflight)
    support.verify_manifest(preflight, args.preflight_sha)
    validate_repo(config, args.expected_head, preflight)
    evidence = support.Evidence(Path(args.evidence))
    status = 'FAIL'
    ssh_master_opened = False
    try:
        assert_targets_absent(config)
        formal = Path(args.formal_evidence)
        support.verify_manifest(formal, args.formal_sha)
        state = json.loads((formal / 'runtime-state.json').read_text(encoding='utf-8'))
        for resource, key in (
            ('clusters', 'cluster_id'),
            ('workers', 'worker_id'),
            ('models', 'model_id'),
        ):
            resource_id = state.get(key)
            if isinstance(resource_id, int):
                code, _ = support.api_json(
                    'GET',
                    f'{config.server_url}v2/{resource}/{resource_id}',
                    config.api_key_file,
                )
                support.require(code == 404, f'{resource} ID remains after cleanup')
        model_id = state.get('model_id')
        if isinstance(model_id, int):
            support.require(
                not any(
                    item.get('model_id') == model_id
                    for item in server_items(config, 'model-instances')
                ),
                'ModelInstance remains after cleanup',
            )
        worker_id = state.get('worker_id')
        if isinstance(worker_id, int):
            support.require(
                not any(
                    item.get('worker_id') == worker_id
                    for item in server_items(config, 'model-files')
                ),
                'ModelFile remains after cleanup',
            )
        support.ensure_ssh_master(config, evidence, 'post-audit-ssh-master')
        ssh_master_opened = True
        baseline = (preflight / 'main-docker-baseline.stdout').read_text(
            encoding='utf-8'
        )
        current = main_docker_snapshot(config)
        evidence.text('main-docker-post.stdout', current)
        support.require(current == baseline, 'main Docker inventory drifted')
        remote = evidence_remote(
            config,
            evidence,
            'remote-post-audit',
            f'''set -o errexit -o nounset -o pipefail
for path in {config.remote_root} {config.remote_run_root} {config.remote_evidence}; do
  test ! -e "$path" && test ! -L "$path"
done
for port in {config.worker_port} {config.metrics_port} {config.remote_server_port}; do
  test -z "$(ss -lnt "sport = :$port" | tail -n +2)"
done
test "$(pgrep -af '[g]pustack-rs|[d]ockerd.*m8acc5h|[l]oopback_proxy.py' | wc -l)" = 0
test "$(pgrep -af '[d]ockerd.*dtk26.04-z100l-source-build/docker-data' | wc -l)" = 0
test "$(awk -v p='{config.remote_docker_data}' '$5 == p || index($5, p "/") == 1 {{ count++ }} END {{ print count + 0 }}' /proc/self/mountinfo)" = 0
python3 - <<'PY'
import stat
from pathlib import Path

cache = Path({str(config.remote_docker_cache)!r})
info = cache.lstat()
if not stat.S_ISDIR(info.st_mode) or cache.is_symlink() or cache.resolve() != cache:
    raise SystemExit('persistent Docker cache identity drifted')
if info.st_uid != 0 or stat.S_IMODE(info.st_mode) & 0o022:
    raise SystemExit('persistent Docker cache permissions drifted')
print('persistent_docker_cache=retained')
PY
cache_image_config={config.remote_docker_data}/image/overlay2/imagedb/content/sha256/{config.runner_image.split(':', 1)[1]}
test -f "$cache_image_config" && test ! -L "$cache_image_config"
test "$(sha256sum "$cache_image_config" | cut -d' ' -f1)" = {config.runner_image.split(':', 1)[1]}
/opt/hyhal/bin/hy-smi
''',
            timeout=180,
        )
        for index in (0, 1):
            pattern = rf'^{index}\s+.*\s0%\s+0\.0%\s+Normal\s*$'
            support.require(
                re.search(pattern, remote.stdout, re.MULTILINE) is not None,
                f'DCU{index} did not return to idle',
            )
        status = 'PASS'
    except Exception as error:
        evidence.text('failure.txt', f'{type(error).__name__}: {error}\n')
    finally:
        if ssh_master_opened:
            try:
                support.close_ssh_master(
                    config, evidence, 'post-audit-ssh-master-close'
                )
            except Exception as error:
                status = 'FAIL'
                evidence.text(
                    'ssh-master-close-failure.txt',
                    f'{type(error).__name__}: {error}\n',
                )
        evidence.text('result.txt', f'status={status}\nstage={AUDIT_STAGE}\n')
        try:
            manifest_sha = evidence.seal()
            print(f'post_audit_evidence={evidence.path}')
            print(f'post_audit_manifest_sha256={manifest_sha}')
        except Exception as error:
            print(f'post-audit evidence sealing failed: {error}', file=sys.stderr)
            return 1
    return 0 if status == 'PASS' else 1


def build_parser() -> argparse.ArgumentParser:
    """Create explicit subcommands so cleanup never inherits execution authority."""
    parser = argparse.ArgumentParser()
    commands = parser.add_subparsers(dest='command', required=True)
    execute_parser = commands.add_parser('execute')
    execute_parser.add_argument('--expected-head', required=True)
    execute_parser.add_argument('--preflight', required=True)
    execute_parser.add_argument('--preflight-sha', required=True)
    execute_parser.add_argument('--evidence', required=True)
    execute_parser.add_argument('--cleanup-evidence', required=True)
    execute_parser.add_argument('--authorization', required=True)
    execute_parser.set_defaults(handler=execute)
    cleanup_parser = commands.add_parser('cleanup')
    cleanup_parser.add_argument('--preflight', required=True)
    cleanup_parser.add_argument('--preflight-sha', required=True)
    cleanup_parser.add_argument('--formal-evidence', required=True)
    cleanup_parser.add_argument('--evidence', required=True)
    cleanup_parser.set_defaults(handler=cleanup_command)
    audit_parser = commands.add_parser('post-audit')
    audit_parser.add_argument('--expected-head', required=True)
    audit_parser.add_argument('--preflight', required=True)
    audit_parser.add_argument('--preflight-sha', required=True)
    audit_parser.add_argument('--evidence', required=True)
    audit_parser.add_argument('--formal-evidence', required=True)
    audit_parser.add_argument('--formal-sha', required=True)
    audit_parser.set_defaults(handler=post_audit)
    return parser


def main() -> None:
    """Run one fail-closed orchestration command."""
    try:
        arguments = build_parser().parse_args()
        code = arguments.handler(arguments)
    except Exception as error:
        print(f'STOP: {error}', file=sys.stderr)
        code = 1
    raise SystemExit(code)


if __name__ == '__main__':
    main()
