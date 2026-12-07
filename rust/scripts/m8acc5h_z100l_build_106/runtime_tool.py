"""Generated remote programs for the zero-device dependency-lock window."""

import shlex
from typing import List

from config import Config


def shell_join(arguments: List[str]) -> str:
    """Render one argv list without shell interpolation."""
    return shlex.join(arguments)


def docker_command(config: Config, *arguments: str) -> List[str]:
    """Address only the isolated Docker daemon."""
    return [
        'docker',
        f'--host=unix://{config.remote_docker_socket}',
        *arguments,
    ]


def lock_generation_python() -> str:
    """Return the remote lock generator that cross-checks pip and wheelhouse hashes."""
    return r'''import email
import hashlib
import json
import re
import sys
import zipfile
from pathlib import Path

root = Path(sys.argv[1])
torch_override_name = sys.argv[2]
triton_override_name = sys.argv[3]
report = json.loads((root / 'resolution.json').read_text(encoding='utf-8'))
wheelhouse = root / 'wheelhouse'


def wheel_metadata(archive_name, expected_name):
    with zipfile.ZipFile(wheelhouse / archive_name) as archive:
        metadata_names = [
            name for name in archive.namelist() if name.endswith('.dist-info/METADATA')
        ]
        if len(metadata_names) != 1:
            raise SystemExit(f'{expected_name} wheel metadata is ambiguous')
        metadata = email.message_from_bytes(archive.read(metadata_names[0]))
    name = re.sub(r'[-_.]+', '-', metadata.get('Name', '')).lower()
    version = metadata.get('Version', '')
    if name != expected_name or not version:
        raise SystemExit(f'override is not a versioned {expected_name} wheel')
    return version

files = {}
digests_by_name = {}
for path in sorted(wheelhouse.iterdir(), key=lambda item: item.name):
    if not path.is_file() or path.is_symlink():
        raise SystemExit(f'invalid wheelhouse entry: {path.name}')
    hasher = hashlib.sha256()
    with path.open('rb') as stream:
        for block in iter(lambda: stream.read(1024 * 1024), b''):
            hasher.update(block)
    digest = hasher.hexdigest()
    if digest in files:
        raise SystemExit(f'duplicate wheelhouse digest: {digest}')
    if path.name in digests_by_name:
        raise SystemExit(f'duplicate wheelhouse filename: {path.name}')
    files[digest] = path.name
    digests_by_name[path.name] = digest

packages = {}
for item in report.get('install', []):
    metadata = item.get('metadata') or {}
    name = re.sub(r'[-_.]+', '-', metadata.get('name', '')).lower()
    version = metadata.get('version', '')
    hashes = (item.get('download_info') or {}).get('archive_info', {}).get(
        'hashes', {}
    )
    digest = hashes.get('sha256')
    if not name or not version or not digest:
        raise SystemExit('resolution entry lacks name, version, or sha256')
    if name in packages and packages[name] != (version, digest):
        raise SystemExit(f'conflicting resolution for {name}')
    if digest not in files:
        raise SystemExit(f'resolved archive missing from wheelhouse: {name}')
    packages[name] = (version, digest)

torch_override_digest = digests_by_name.get(torch_override_name)
triton_override_digest = digests_by_name.get(triton_override_name)
if not torch_override_digest:
    raise SystemExit('frozen vendor Torch wheel is missing from wheelhouse')
if not triton_override_digest:
    raise SystemExit('frozen vendor Triton wheel is missing from wheelhouse')
report_hashes = {digest for _, digest in packages.values()}
expected_report_hashes = set(files) - {triton_override_digest}
if report_hashes != expected_report_hashes:
    extra = sorted(report_hashes - expected_report_hashes)
    missing = sorted(expected_report_hashes - report_hashes)
    raise SystemExit(f'wheelhouse/report mismatch extra={extra} missing={missing}')

if 'torch' not in packages or 'triton' not in packages:
    raise SystemExit('resolver did not expose the Torch and Triton override boundary')
torch_version, resolved_torch_digest = packages['torch']
resolved_triton_version, resolved_triton_digest = packages['triton']
if resolved_torch_digest != torch_override_digest:
    raise SystemExit('resolver did not select the frozen vendor Torch wheel')
if resolved_triton_digest == triton_override_digest:
    raise SystemExit('resolver unexpectedly selected the vendor Triton override')
torch_metadata_version = wheel_metadata(torch_override_name, 'torch')
triton_override_version = wheel_metadata(triton_override_name, 'triton')
if torch_metadata_version != torch_version:
    raise SystemExit('Torch report and wheel metadata versions differ')

discarded_triton_archive = files.pop(resolved_triton_digest)
del digests_by_name[discarded_triton_archive]
(wheelhouse / discarded_triton_archive).unlink()
normal_packages = {
    name: value for name, value in packages.items() if name not in {'torch', 'triton'}
}

lines = [
    f'{name}=={version} --hash=sha256:{digest}'
    for name, (version, digest) in sorted(normal_packages.items())
]
(root / 'resolved-requirements.txt').write_text(
    '\n'.join(lines) + '\n', encoding='utf-8'
)
(root / 'vendor-overrides.txt').write_text(
    '\n'.join(
        [
            f'torch=={torch_metadata_version} --hash=sha256:{torch_override_digest}',
            f'triton=={triton_override_version} --hash=sha256:{triton_override_digest}',
        ]
    )
    + '\n',
    encoding='utf-8',
)
(root / 'wheelhouse.sha256').write_text(
    ''.join(f'{digest}  wheelhouse/{files[digest]}\n' for digest in sorted(files)),
    encoding='utf-8',
)
(root / 'lock-summary.json').write_text(
    json.dumps(
        {
            'archive_count': len(files),
            'discarded_resolver_packages': {
                'triton': {
                    'archive': discarded_triton_archive,
                    'sha256': resolved_triton_digest,
                    'version': resolved_triton_version,
                }
            },
            'package_count': len(normal_packages),
            'packages': {
                name: {
                    'archive': files[digest],
                    'sha256': digest,
                    'version': version,
                }
                for name, (version, digest) in sorted(normal_packages.items())
            },
            'vendor_overrides': {
                'torch': {
                    'archive': torch_override_name,
                    'install_mode': 'no-deps',
                    'sha256': torch_override_digest,
                    'version': torch_metadata_version,
                },
                'triton': {
                    'archive': triton_override_name,
                    'install_mode': 'no-deps',
                    'sha256': triton_override_digest,
                    'version': triton_override_version,
                }
            },
        },
        indent=2,
        sort_keys=True,
    )
    + '\n',
    encoding='utf-8',
)
'''


def cleanup_script(config: Config) -> str:
    """Stop only the isolated daemon and remove incomplete lock state."""
    socket = shlex.quote(str(config.remote_docker_socket))
    run_root = shlex.quote(str(config.remote_run_root))
    remote_root = shlex.quote(str(config.remote_root))
    lock = shlex.quote(str(config.remote_lock))
    lock_temp = shlex.quote(str(config.remote_lock_temp))
    pidfile = shlex.quote(str(config.remote_docker_pid))
    expected = [
        f'--host=unix://{config.remote_docker_socket}',
        f'--data-root={config.remote_docker_data}',
        f'--exec-root={config.remote_docker_exec}',
        f'--pidfile={config.remote_docker_pid}',
    ]
    expected_checks = '\n'.join(
        f'''case "\n$argv\n" in
  *$'\n'{shlex.quote(value)}$'\n'*) ;;
  *) printf 'STOP: dockerd argv is missing %s\\n' {shlex.quote(value)} >&2; exit 1 ;;
esac'''
        for value in expected
    )
    docker = shell_join(
        docker_command(
            config,
            'ps',
            '-aq',
            '--filter',
            f'label={config.owner_label}={config.owner_value}',
        )
    )
    return f'''set -o errexit -o nounset -o pipefail
umask 077

if [ -S {socket} ] && {shell_join(docker_command(config, 'info'))} >/dev/null 2>&1; then
  ids="$({docker})"
  if [ -n "$ids" ]; then
    {shell_join(docker_command(config, 'rm', '-f'))} $ids
  fi
fi

if [ -f {pidfile} ]; then
  pid="$(cat {pidfile})"
  case "$pid" in (*[!0-9]*|'') printf 'STOP: invalid dockerd PID\\n' >&2; exit 1;; esac
  if kill -0 "$pid" 2>/dev/null; then
    test "$(readlink -f "/proc/$pid/exe")" = "$(readlink -f "$(command -v dockerd)")"
    argv="$(tr '\\0' '\\n' < "/proc/$pid/cmdline")"
{expected_checks}
    kill -TERM "$pid"
    for _ in $(seq 1 60); do
      kill -0 "$pid" 2>/dev/null || break
      sleep 1
    done
    kill -0 "$pid" 2>/dev/null && {{ printf 'STOP: dockerd did not stop\\n' >&2; exit 1; }}
  fi
fi

test "$(pgrep -af '[d]ockerd.*z100l-source-build' | wc -l)" -eq 0

owned_mounts="$(findmnt -rn -o TARGET | awk -v root={run_root} '$0 == root || index($0, root "/") == 1')"
if [ -n "$owned_mounts" ]; then
  while IFS= read -r target; do
    case "$target" in
      {run_root}/docker-exec/netns/*) umount "$target" ;;
      *) printf 'STOP: unexpected owned mount: %s\n' "$target" >&2; exit 1 ;;
    esac
  done < <(printf '%s\n' "$owned_mounts" | sort -r)
fi
test "$(findmnt -rn -o TARGET | awk -v root={run_root} '$0 == root || index($0, root "/") == 1' | wc -l)" -eq 0

for path in {run_root} {lock_temp}; do
  if [ -e "$path" ] || [ -L "$path" ]; then
    test -d "$path" && test ! -L "$path"
    case "$(readlink -f "$path")" in
      {run_root}|{lock_temp}) ;;
      *) printf 'STOP: cleanup path escaped: %s\\n' "$path" >&2; exit 1 ;;
    esac
    test "$(findmnt -rn -o TARGET | awk -v root="$path" '$0 == root || index($0, root "/") == 1' | wc -l)" -eq 0
    rm -rf --one-file-system -- "$path"
  fi
done

if [ -d {remote_root} ] && [ ! -e {lock}/.complete ]; then
  test ! -L {remote_root}
  test "$(readlink -f {remote_root})" = {remote_root}
  test "$(findmnt -rn -o TARGET | awk -v root={remote_root} '$0 == root || index($0, root "/") == 1' | wc -l)" -eq 0
  rm -rf --one-file-system -- {remote_root}
fi
printf 'dependency_lock_cleanup=PASS\n'
'''


def dependency_lock_script(config: Config) -> str:
    """Create and verify a hashed wheelhouse without accelerator devices."""
    source = str(config.source_root)
    lock_temp = str(config.remote_lock_temp)
    lock = str(config.remote_lock)
    run_root = str(config.remote_run_root)
    cache = str(config.remote_cache)
    docker_data = str(config.remote_docker_data)
    docker_exec = str(config.remote_docker_exec)
    docker_socket = str(config.remote_docker_socket)
    docker_pid = str(config.remote_docker_pid)
    remote_root = str(config.remote_root)
    torch_override_name = config.torch_wheel_url.rsplit('/', 1)[1]
    triton_override_name = config.vendor_triton_wheel_url.rsplit('/', 1)[1]
    resolve_command = (
        '. /opt/dtk/env.sh >/dev/null 2>&1 && '
        "awk '!/^-r[[:space:]]+common\\.txt$/ && "
        "!/^triton[[:space:]]+@/' "
        '/source/requirements/dcu-build.txt > /lock/resolver-build.txt && '
        'python3 -m pip install --dry-run --ignore-installed '
        '--only-binary=:all: --report /lock/resolution.json '
        '-r /source/requirements/common.txt -r /lock/resolver-build.txt && '
        'python3 -m pip download --only-binary=:all: '
        '--dest /lock/wheelhouse -r /source/requirements/common.txt '
        '-r /lock/resolver-build.txt && '
        'python3 -m pip download --only-binary=:all: --no-deps '
        f'--dest /lock/wheelhouse {config.vendor_triton_wheel_url}'
    )
    resolve = shell_join(
        docker_command(
            config,
            'run',
            '--rm',
            '--name',
            config.lock_container_name,
            '--network=host',
            f'--memory={config.build_memory_bytes}',
            f'--memory-swap={config.build_memory_bytes}',
            '--pids-limit=2048',
            '--cap-drop=ALL',
            '--security-opt=no-new-privileges:true',
            '--security-opt=label=disable',
            '--label',
            f'{config.owner_label}={config.owner_value}',
            '--mount',
            f'type=bind,src={source},dst=/source,readonly',
            '--mount',
            f'type=bind,src={lock_temp},dst=/lock',
            '--entrypoint=/bin/bash',
            config.base_image_digest,
            '-lc',
            resolve_command,
        )
    )
    verify_command = (
        'python3 -m pip install --target /tmp/offline-verify '
        '--no-index --find-links=/lock/wheelhouse --no-deps --require-hashes '
        '-r /lock/resolved-requirements.txt && '
        'python3 -m pip install --target /tmp/offline-verify '
        '--no-index --find-links=/lock/wheelhouse --no-deps --require-hashes '
        '-r /lock/vendor-overrides.txt'
    )
    verify = shell_join(
        docker_command(
            config,
            'run',
            '--rm',
            '--name',
            f'{config.lock_container_name}-verify',
            '--network=none',
            f'--memory={config.build_memory_bytes}',
            f'--memory-swap={config.build_memory_bytes}',
            '--pids-limit=2048',
            '--cap-drop=ALL',
            '--security-opt=no-new-privileges:true',
            '--security-opt=label=disable',
            '--label',
            f'{config.owner_label}={config.owner_value}',
            '--mount',
            f'type=bind,src={lock_temp},dst=/lock,readonly',
            '--entrypoint=/bin/bash',
            config.base_image_digest,
            '-lc',
            verify_command,
        )
    )
    dockerd = shell_join(
        [
            'dockerd',
            f'--host=unix://{docker_socket}',
            f'--data-root={docker_data}',
            f'--exec-root={docker_exec}',
            f'--pidfile={docker_pid}',
            '--bridge=none',
            '--iptables=false',
            '--ip-forward=false',
            '--ip-masq=false',
            '--log-level=error',
        ]
    )
    pull = shell_join(docker_command(config, 'pull', config.base_image_digest))
    inspect = shell_join(
        docker_command(
            config,
            'image',
            'inspect',
            '--format',
            '{{.Id}}',
            config.base_image_digest,
        )
    )
    lock_manifest = shell_join(
        [
            'sha256sum',
            'resolution.json',
            'resolver-build.txt',
            'resolved-requirements.txt',
            'vendor-overrides.txt',
            'wheelhouse.sha256',
            'lock-summary.json',
        ]
    )
    generator = lock_generation_python()
    return f'''set -o errexit -o nounset -o pipefail
umask 077

fail() {{ printf 'STOP: %s\\n' "$*" >&2; exit 1; }}
test "$(hostname)" = {shlex.quote(config.hygon_hostname)}
test "$(git -C {shlex.quote(source)} rev-parse HEAD)" = {shlex.quote(config.source_commit)}
test -z "$(git -C {shlex.quote(source)} status --porcelain)"
available_before="$(df -B1 --output=avail /data | tail -n 1 | tr -d ' ')"
for path in {shlex.quote(remote_root)} {shlex.quote(run_root)}; do
  test ! -e "$path" && test ! -L "$path"
done

install -d -m 0700 {shlex.quote(remote_root)} {shlex.quote(run_root)}
if [ -e {shlex.quote(cache)} ] || [ -L {shlex.quote(cache)} ]; then
  test -d {shlex.quote(cache)} && test ! -L {shlex.quote(cache)}
  test "$(readlink -f {shlex.quote(cache)})" = {shlex.quote(cache)}
  case "$(stat -c '%a:%u' {shlex.quote(cache)})" in 710:0) ;; *) fail 'cache metadata drifted' ;; esac
  test "$available_before" -ge {config.minimum_post_lock_available_bytes} || fail 'cached build space is below gate'
else
  test "$available_before" -ge {config.minimum_data_available_bytes} || fail 'initial build space is below gate'
  install -d -m 0710 {shlex.quote(cache)}
fi
install -d -m 0700 {shlex.quote(docker_data)} {shlex.quote(docker_exec)} {shlex.quote(lock_temp)}
install -d -m 0700 {shlex.quote(lock_temp + '/wheelhouse')}

{dockerd} >{shlex.quote(run_root + '/dockerd.log')} 2>&1 &
launcher_pid=$!
for _ in $(seq 1 120); do
  [ -S {shlex.quote(docker_socket)} ] && {shell_join(docker_command(config, 'info'))} >/dev/null 2>&1 && break
  kill -0 "$launcher_pid" 2>/dev/null || fail 'isolated dockerd exited'
  sleep 1
done
[ -S {shlex.quote(docker_socket)} ] || fail 'isolated Docker socket did not appear'

{pull}
image_id="$({inspect})"
test "$image_id" = {shlex.quote(config.base_image_id)} || fail 'base image ID drifted'
{resolve}

python3 - {shlex.quote(lock_temp)} {shlex.quote(torch_override_name)} {shlex.quote(triton_override_name)} <<'PY'
{generator}PY

(cd {shlex.quote(lock_temp)} && sha256sum -c wheelhouse.sha256)
{verify}

printf '%s\\n' "$image_id" > {shlex.quote(lock_temp + '/base-image-id.txt')}
printf '%s\\n' {shlex.quote(config.source_commit)} > {shlex.quote(lock_temp + '/source-commit.txt')}
printf '%s\\n' {shlex.quote(config.triton_commit)} > {shlex.quote(lock_temp + '/triton-commit.txt')}
(cd {shlex.quote(lock_temp)} && {lock_manifest} > lock-files.sha256)
printf 'complete\\n' > {shlex.quote(lock_temp + '/.complete')}
chmod -R go-rwx {shlex.quote(lock_temp)}
mv -- {shlex.quote(lock_temp)} {shlex.quote(lock)}

available="$(df -B1 --output=avail /data | tail -n 1 | tr -d ' ')"
test "$available" -ge {config.minimum_post_lock_available_bytes} || fail 'post-lock space is below build gate'
printf 'base_image_id=%s\\n' "$image_id"
printf 'post_lock_available_bytes=%s\\n' "$available"
printf 'dependency_lock=PASS\\n'
'''


def post_audit_script(config: Config, expect_complete: bool) -> str:
    """Verify the persistent result and all ephemeral boundaries."""
    expected = 'present' if expect_complete else 'absent'
    lock = shlex.quote(str(config.remote_lock))
    complete_check = (
        f'''test -f {shlex.quote(str(config.remote_lock / ".complete"))}
(cd {lock} && sha256sum -c lock-files.sha256)
(cd {lock} && sha256sum -c wheelhouse.sha256)'''
        if expect_complete
        else f'test ! -e {shlex.quote(str(config.remote_root))}'
    )
    return f'''set -o errexit -o nounset -o pipefail
test "$(pgrep -af '[d]ockerd.*z100l-source-build|[p]ip.*dependency-lock' | wc -l)" -eq 0
test ! -e {shlex.quote(str(config.remote_run_root))}
test "$(findmnt -rn -o TARGET | awk -v root={shlex.quote(str(config.remote_run_root))} '$0 == root || index($0, root "/") == 1' | wc -l)" -eq 0
test "$(findmnt -rn -o TARGET | awk -v root={shlex.quote(str(config.remote_root))} '$0 == root || index($0, root "/") == 1' | wc -l)" -eq 0
{complete_check}
if [ -e {shlex.quote(str(config.remote_cache))} ] || [ -L {shlex.quote(str(config.remote_cache))} ]; then
  test -d {shlex.quote(str(config.remote_cache))}
  test ! -L {shlex.quote(str(config.remote_cache))}
  test "$(stat -c '%a:%u' {shlex.quote(str(config.remote_cache))})" = '710:0'
  printf 'dependency_cache_state=present\n'
else
  printf 'dependency_cache_state=absent\n'
fi
printf 'dependency_lock_state={expected}\n'
printf 'post_audit=PASS\n'
'''
