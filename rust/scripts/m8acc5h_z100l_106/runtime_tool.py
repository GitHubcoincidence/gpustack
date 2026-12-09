#!/usr/bin/env python3
"""Plan, execute, clean, and audit the source-built Z100L Runner diagnostic."""

import argparse
import hashlib
import json
import os
import re
import shlex
import subprocess
from pathlib import Path
from typing import Any, Dict, List

from config import Config
import support


def git_text(config: Config, *arguments: str) -> str:
    """Read one Git value from the 106 working tree."""
    result = support.run(['git', *arguments], cwd=config.repo)
    support.require(result.returncode == 0, f'git command failed: {arguments}')
    return result.stdout.strip()


def evidence_remote(
    config: Config,
    evidence: support.Evidence,
    name: str,
    script: str,
    timeout: int = 60,
    check: bool = True,
) -> subprocess.CompletedProcess[str]:
    """Run one remote step and save its complete result."""
    result = support.remote(config, script, timeout=timeout)
    evidence.text(f'{name}.stdout', result.stdout)
    evidence.text(f'{name}.stderr', result.stderr)
    evidence.text(f'{name}.exit', f'{result.returncode}\n')
    if check:
        support.require(result.returncode == 0, f'{name} failed')
    return result


def docker_host(config: Config) -> List[str]:
    """Return the fixed isolated Docker CLI prefix."""
    return ['docker', '--host', f'unix://{config.remote_docker_socket}']


def common_container_args(
    config: Config,
    name: str,
    network: str,
    devices: bool,
    model: bool = False,
    candidate: bool = True,
) -> List[str]:
    """Build the immutable ownership, mount, and isolation tuple."""
    arguments = [
        *docker_host(config),
        'run',
        '--name',
        name,
        '--label',
        f'{config.owner_label}={config.owner_value}',
        '--network',
        network,
        '--shm-size',
        '4g',
        '--security-opt',
        'no-new-privileges:true',
        '--security-opt',
        'seccomp=unconfined',
        '--security-opt',
        'label=disable',
        '--entrypoint',
        '/bin/bash',
    ]
    if candidate:
        arguments.extend(
            [
                '--mount',
                f'type=bind,src={config.remote_root}/probes,dst=/opt/z100l-probes,readonly',
            ]
        )
    if devices:
        arguments.extend(
            [
                '--env',
                'HYGON_VISIBLE_DEVICES=void',
                '--mount',
                f'type=bind,src={config.hyhal_path},dst=/opt/hyhal,readonly',
            ]
        )
        for path in config.device_paths:
            arguments.extend(['--device', f'{path}:{path}:rwm'])
    if model:
        arguments.extend(
            [
                '--mount',
                f'type=bind,src={config.model_path},dst=/models/qwen25,readonly',
            ]
        )
    return arguments


def device_contract(config: Config) -> str:
    """Require selected nodes and reject the second DCU inside the container."""
    lines = [f'test -c {shlex.quote(str(path))}' for path in config.device_paths]
    lines.extend(
        f'test ! -e {shlex.quote(str(path))}' for path in config.denied_device_paths
    )
    return '\n'.join(lines)


def plan_value(config: Config) -> Dict[str, Any]:
    """Return the complete no-side-effect diagnostic plan."""
    metadata_name = f'{config.container_prefix}-metadata'
    torch_name = f'{config.container_prefix}-torch'
    rmsnorm_name = f'{config.container_prefix}-rmsnorm'
    vllm_name = f'{config.container_prefix}-vllm'
    return {
        'authorization_stage': config.authorization_stage,
        'candidate_image': {
            'archive': str(config.image_archive),
            'archive_bytes': config.image_archive_bytes,
            'archive_sha256': config.image_archive_sha256,
            'id': config.image_id,
            'size_bytes': config.image_size_bytes,
            'tag': config.image_tag,
        },
        'candidate_inputs': {
            'artifact_manifest': str(config.artifact_manifest),
            'artifact_manifest_sha256': config.artifact_manifest_sha256,
            'external_overlays': [],
        },
        'containers': [metadata_name, torch_name, rmsnorm_name, vllm_name],
        'devices': [str(path) for path in config.device_paths],
        'denied_devices': [str(path) for path in config.denied_device_paths],
        'model': {
            'path': str(config.model_path),
            'served_name': config.served_model_name,
        },
        'phases': [
            'source-image-metadata-without-DCU',
            'single-DCU-Torch-and-Triton',
            'single-DCU-vLLM-RMSNorm-reference-comparison',
            'single-DCU-vLLM-health-models-and-three-completions',
            'exact-cleanup-and-post-audit',
        ],
        'persistent_cache': str(config.remote_cache),
        'port': config.vllm_port,
    }


def validate_inputs(
    config: Config,
    expected_head: str,
    preflight: Path,
    preflight_sha: str,
    authorization: Path,
) -> Dict[str, Any]:
    """Validate source, sealed preflight, and one-time authorization."""
    support.require(
        git_text(config, 'rev-parse', 'HEAD') == expected_head, 'HEAD drifted'
    )
    support.require(
        git_text(config, 'rev-parse', 'origin/codex/rust-worker') == expected_head,
        'origin reference drifted',
    )
    support.require(
        git_text(config, 'status', '--porcelain') == '', 'worktree is dirty'
    )
    support.verify_manifest(preflight, preflight_sha)
    return support.validate_authorization(
        authorization,
        expected_head,
        preflight_sha,
        config.authorization_stage,
    )


def remote_pre_mutation_gate(
    config: Config, evidence: support.Evidence, preflight: Path
) -> None:
    """Recheck mutable host facts immediately before entering the window."""
    image_digest = config.image_id.split(':', 1)[1]
    script = f'''set -o errexit -o nounset -o pipefail
printf 'hostname=%s\n' "$(hostname)"
printf 'data_available_bytes=%s\n' "$(df -B1 --output=avail /data | tail -n 1 | tr -d ' ')"
test -d {config.artifact_root} && test ! -L {config.artifact_root}
test "$(readlink -f {config.artifact_root})" = {config.artifact_root}
test -f {config.image_archive} && test ! -L {config.image_archive}
test -f {config.artifact_manifest} && test ! -L {config.artifact_manifest}
test "$(cat {config.artifact_root}/.complete)" = complete
(cd {config.artifact_root} && sha256sum -c artifact-files.sha256 >&2)
archive_sha="$(sha256sum {config.image_archive} | cut -d' ' -f1)"
grep -Fqx "$archive_sha  image.tar.gz" {config.artifact_manifest}
printf 'artifact_metadata=%s\n' "$(stat -c '%a:%u:%h' {config.artifact_root})"
printf 'archive_bytes=%s\n' "$(stat -c '%s' {config.image_archive})"
printf 'archive_sha256=%s\n' "$archive_sha"
printf 'artifact_manifest_sha256=%s\n' "$(sha256sum {config.artifact_manifest} | cut -d' ' -f1)"
printf 'model_total_bytes=%s\n' "$(du -sb {config.model_path} | awk '{{print $1}}')"
printf 'model_file_count=%s\n' "$(find {config.model_path} -maxdepth 1 -type f | wc -l)"
printf 'target_main_containers=%s\n' "$(docker ps -aq --filter label={config.owner_label}={config.owner_value} | wc -l)"
printf 'target_processes=%s\n' "$(pgrep -af '[d]ockerd.*z100l-source-diagnostic|[v]llm.*{config.served_model_name}' | wc -l)"
printf 'target_port_listeners=%s\n' "$(ss -lnt 'sport = :{config.vllm_port}' | tail -n +2 | wc -l)"
printf 'cache_dockerd_processes=%s\n' "$(pgrep -af '[d]ockerd.*dtk26.04-z100l-source-build/docker-data' | wc -l)"
printf 'cache_mounts=%s\n' "$(awk -v p='{config.remote_docker_data}' '$5 == p || index($5, p "/") == 1 {{ count++ }} END {{ print count + 0 }}' /proc/self/mountinfo)"
for path in {config.remote_root} {config.remote_run_root}; do
  test ! -e "$path" && test ! -L "$path"
done
test -d {config.remote_cache} && test ! -L {config.remote_cache}
test "$(readlink -f {config.remote_cache})" = {config.remote_cache}
test "$(stat -c '%a:%u' {config.remote_cache})" = 710:0
test -d {config.remote_docker_data} && test ! -L {config.remote_docker_data}
cache_image_config={config.remote_docker_data}/image/overlay2/imagedb/content/sha256/{image_digest}
test -f "$cache_image_config" && test ! -L "$cache_image_config"
test "$(sha256sum "$cache_image_config" | cut -d' ' -f1)" = {image_digest}
printf 'cache_state=present\n'
printf 'cache_image_config_sha256=%s\n' "$(sha256sum "$cache_image_config" | cut -d' ' -f1)"
for path in {' '.join(str(path) for path in config.device_paths + config.denied_device_paths)}; do
  test -c "$path"
done
test -d {config.hyhal_path} && test ! -L {config.hyhal_path}
printf 'device_contract=present\n'
'''
    result = evidence_remote(
        config, evidence, 'pre-mutation-facts', script, timeout=180
    )
    facts = support.parse_key_values(result.stdout)
    support.require(facts.get('hostname') == config.hygon_hostname, 'hostname drifted')
    support.require(
        int(facts.get('data_available_bytes', '0'))
        >= config.minimum_data_available_bytes,
        '/data free space is below the diagnostic floor',
    )
    support.require(
        facts.get('artifact_metadata', '').startswith('700:0:'),
        'artifact metadata drifted',
    )
    support.require(
        facts.get('archive_bytes') == str(config.image_archive_bytes),
        'candidate archive size drifted',
    )
    support.require(
        facts.get('archive_sha256') == config.image_archive_sha256,
        'candidate archive digest drifted',
    )
    support.require(
        facts.get('artifact_manifest_sha256') == config.artifact_manifest_sha256,
        'artifact manifest drifted',
    )
    support.require(
        facts.get('cache_state') == 'present', 'candidate cache is unavailable'
    )
    support.require(
        facts.get('cache_image_config_sha256') == image_digest,
        'cached image config drifted',
    )
    support.require(
        facts.get('model_total_bytes') == str(config.model_total_bytes),
        'model byte count drifted',
    )
    support.require(
        facts.get('model_file_count') == str(config.model_file_count),
        'model file count drifted',
    )
    for fact in (
        'target_main_containers',
        'target_processes',
        'target_port_listeners',
        'cache_dockerd_processes',
        'cache_mounts',
    ):
        support.require(facts.get(fact) == '0', f'{fact} is not zero')
    support.require(facts.get('device_contract') == 'present', 'device nodes drifted')
    smi = evidence_remote(
        config,
        evidence,
        'pre-mutation-hy-smi',
        '/opt/hyhal/bin/hy-smi\n',
        timeout=120,
    )
    for index in (0, 1):
        pattern = rf'^{index}\s+.*\s0%\s+0\.0%\s+Normal\s*$'
        support.require(
            re.search(pattern, smi.stdout, re.MULTILINE) is not None,
            f'DCU{index} is not idle at window entry',
        )
    snapshot = evidence_remote(
        config,
        evidence,
        'pre-mutation-main-docker',
        '''set -o errexit -o nounset -o pipefail
printf '[containers]\n'
docker ps -aq --no-trunc | sort
printf '[images]\n'
docker image ls -q --no-trunc | sort -u
''',
        timeout=120,
    )
    baseline = (preflight / 'main-docker-baseline.stdout').read_text(encoding='utf-8')
    support.require(snapshot.stdout == baseline, 'main Docker identity drifted')
    model_hashes = evidence_remote(
        config,
        evidence,
        'pre-mutation-model-hashes',
        f'''set -o errexit -o nounset -o pipefail
find {config.model_path} -maxdepth 1 -type f -print0 | sort -z | xargs -0 sha256sum
''',
        timeout=600,
    )
    expected_hashes = (preflight / 'model-hashes.stdout').read_text(encoding='utf-8')
    support.require(model_hashes.stdout == expected_hashes, 'model manifest drifted')


def prepare_remote(config: Config, evidence: support.Evidence) -> None:
    """Create protected roots and stage only hash-verified probes."""
    script = f'''set -o errexit -o nounset -o pipefail
umask 077
test ! -e {config.remote_root} && test ! -L {config.remote_root}
test ! -e {config.remote_run_root} && test ! -L {config.remote_run_root}
install -d -m 0700 {config.remote_root}/probes
install -d -m 0700 {config.remote_run_root}
test -d {config.remote_cache} && test ! -L {config.remote_cache}
test "$(readlink -f {config.remote_cache})" = {config.remote_cache}
test "$(stat -c '%a:%u' {config.remote_cache})" = 710:0
test -d {config.remote_docker_data} && test ! -L {config.remote_docker_data}
printf '{{"prepared":true}}\n'
'''
    evidence_remote(config, evidence, 'remote-prepare', script, timeout=600)
    for probe in config.probe_files():
        result = support.run(
            config.scp_command(probe, config.remote_root / 'probes' / probe.name),
            timeout=120,
        )
        evidence.text(f'copy-{probe.name}.stdout', result.stdout)
        evidence.text(f'copy-{probe.name}.stderr', result.stderr)
        evidence.text(f'copy-{probe.name}.exit', f'{result.returncode}\n')
        support.require(result.returncode == 0, f'copy failed: {probe.name}')
    hashes = ' '.join(
        f'{support.sha256_file(path)}:{path.name}' for path in config.probe_files()
    )
    verify = f'''set -o errexit -o nounset -o pipefail
chmod 0444 {config.remote_root}/probes/*.py
for expected in {hashes}; do
  digest="${{expected%%:*}}"
  name="${{expected#*:}}"
  test "$(sha256sum {config.remote_root}/probes/$name | cut -d' ' -f1)" = "$digest"
done
printf '{{"probe_identity":"verified"}}\n'
'''
    evidence_remote(config, evidence, 'remote-probe-identity', verify)


def start_docker(config: Config, evidence: support.Evidence) -> None:
    """Start the bridge-less daemon and verify the archived image can load."""
    script = f'''set -o errexit -o nounset -o pipefail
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
    test "$(docker --host unix://{config.remote_docker_socket} image inspect {config.image_id} --format '{{{{.Id}}}}|{{{{.Architecture}}}}|{{{{.Os}}}}')" = '{config.image_id}|amd64|linux'
    gzip -cd {config.image_archive} | docker --host unix://{config.remote_docker_socket} image load
    test "$(docker --host unix://{config.remote_docker_socket} image inspect {config.image_tag} --format '{{{{.Id}}}}|{{{{.Architecture}}}}|{{{{.Os}}}}')" = '{config.image_id}|amd64|linux'
    docker --host unix://{config.remote_docker_socket} info --format '{{{{json .}}}}'
    exit 0
  fi
  sleep 1
done
tail -n 100 {config.remote_root}/dockerd.stderr >&2 || true
exit 1
'''
    evidence_remote(config, evidence, 'isolated-docker-start', script, timeout=7200)


def remove_container(
    config: Config, evidence: support.Evidence, name: str, prefix: str
) -> None:
    """Capture and remove one exact diagnostic container."""
    inspect = f'''set -o errexit -o nounset -o pipefail
docker --host unix://{config.remote_docker_socket} inspect {shlex.quote(name)}
'''
    evidence_remote(config, evidence, f'{prefix}-inspect', inspect, check=False)
    logs = f'''set -o errexit -o nounset -o pipefail
docker --host unix://{config.remote_docker_socket} logs {shlex.quote(name)}
'''
    evidence_remote(config, evidence, f'{prefix}-logs', logs, check=False)
    remove = f'''set -o errexit -o nounset -o pipefail
if docker --host unix://{config.remote_docker_socket} inspect {shlex.quote(name)} >/dev/null 2>&1; then
  owner="$(docker --host unix://{config.remote_docker_socket} inspect {shlex.quote(name)} --format '{{{{index .Config.Labels "{config.owner_label}"}}}}')"
  test "$owner" = {config.owner_value}
  docker --host unix://{config.remote_docker_socket} rm --force {shlex.quote(name)}
else
  printf 'container_absent=%s\n' {shlex.quote(name)}
fi
'''
    evidence_remote(config, evidence, f'{prefix}-remove', remove)


def run_probe_container(
    config: Config,
    evidence: support.Evidence,
    name: str,
    prefix: str,
    command: str,
    devices: bool,
    timeout: int,
    candidate: bool = True,
) -> None:
    """Run one bounded container and preserve diagnostics before removal."""
    arguments = common_container_args(
        config, name, 'none', devices, candidate=candidate
    )
    arguments.extend([config.image_id, '-ceu', command])
    result = evidence_remote(
        config,
        evidence,
        f'{prefix}-run',
        'set -o errexit -o nounset -o pipefail\n' + shlex.join(arguments) + '\n',
        timeout=timeout,
        check=False,
    )
    try:
        remove_container(config, evidence, name, prefix)
    finally:
        support.require(result.returncode == 0, f'{prefix} failed')


def metadata_phase(config: Config, evidence: support.Evidence) -> None:
    """Record package and platform metadata without exposing a DCU."""
    command = '''python3 - <<'PY'
import importlib.metadata
import json
import platform
from pathlib import Path

import vllm

packages = {}
for name in ('torch', 'triton', 'vllm', 'vllm-hcu'):
    try:
        packages[name] = importlib.metadata.version(name)
    except importlib.metadata.PackageNotFoundError:
        packages[name] = None
if not packages['torch'].startswith('2.11.0'):
    raise RuntimeError(f'unexpected Torch version: {packages["torch"]}')
if packages['triton'] != '3.6.0':
    raise RuntimeError(f'unexpected Triton version: {packages["triton"]}')
if packages['vllm'] != '0.1.3+dtk2604':
    raise RuntimeError(f'unexpected vLLM version: {packages["vllm"]}')
module_path = Path(vllm.__file__).resolve()
if not module_path.is_relative_to(Path('/opt/gpustack-z100-vllm')):
    raise RuntimeError(f'vLLM escaped the frozen source root: {module_path}')
print(
    json.dumps(
        {
            'packages': packages,
            'platform': platform.platform(),
            'vllm_module_path': str(module_path),
        },
        sort_keys=True,
    )
)
PY'''
    run_probe_container(
        config,
        evidence,
        f'{config.container_prefix}-metadata',
        'metadata',
        command,
        False,
        300,
        candidate=False,
    )


def torch_triton_phase(config: Config, evidence: support.Evidence) -> None:
    """Run the deterministic Torch and Triton probe on only DCU0."""
    prefix = device_contract(config) + '\n'
    run_probe_container(
        config,
        evidence,
        f'{config.container_prefix}-torch',
        'torch-triton',
        prefix + 'python3 /opt/z100l-probes/torch_triton_probe.py',
        True,
        1200,
    )


def rmsnorm_phase(config: Config, evidence: support.Evidence) -> None:
    """Compare the public vLLM RMSNorm path with a Torch reference on DCU0."""
    prefix = device_contract(config) + '\n'
    run_probe_container(
        config,
        evidence,
        f'{config.container_prefix}-rmsnorm',
        'rmsnorm',
        prefix + 'python3 /opt/z100l-probes/rmsnorm_probe.py',
        True,
        1200,
    )


def vllm_phase(config: Config, evidence: support.Evidence) -> None:
    """Start vLLM, prove readiness, and issue three deterministic completions."""
    name = f'{config.container_prefix}-vllm'
    command = (
        device_contract(config)
        + '\nexec vllm serve /models/qwen25 '
        + f'--host 127.0.0.1 --port {config.vllm_port} '
        + f'--served-model-name {config.served_model_name} '
        + '--tensor-parallel-size 1 --max-model-len 2048 '
        + '--gpu-memory-utilization 0.5 --dtype bfloat16 --enforce-eager'
    )
    arguments = common_container_args(config, name, 'host', True, model=True)
    arguments.extend(['--detach', config.image_id, '-ceu', command])
    start = evidence_remote(
        config,
        evidence,
        'vllm-start',
        'set -o errexit -o nounset -o pipefail\n' + shlex.join(arguments) + '\n',
        timeout=120,
    )
    container_id = start.stdout.strip()
    support.require(
        re.fullmatch(r'[0-9a-f]{64}', container_id) is not None,
        'vLLM container ID is invalid',
    )
    try:
        readiness = f'''set -o errexit -o nounset -o pipefail
for _ in $(seq 1 900); do
  state="$(docker --host unix://{config.remote_docker_socket} inspect {name} --format '{{{{.State.Status}}}}')"
  if [ "$state" != running ]; then
    docker --host unix://{config.remote_docker_socket} logs {name} >&2 || true
    exit 31
  fi
  code="$(curl --silent --output /dev/null --write-out '%{{http_code}}' --max-time 3 http://127.0.0.1:{config.vllm_port}/health || true)"
  if [ "$code" = 200 ]; then
    printf 'health_http=200\n'
    exit 0
  fi
  sleep 1
done
exit 32
'''
        evidence_remote(config, evidence, 'vllm-readiness', readiness, timeout=960)
        inference = f'''set -o errexit -o nounset -o pipefail
python3 {config.remote_root}/probes/inference_probe.py \
  --base-url http://127.0.0.1:{config.vllm_port} \
  --model {config.served_model_name}
'''
        evidence_remote(config, evidence, 'vllm-inference', inference, timeout=180)
        smi = evidence_remote(
            config, evidence, 'hy-smi-during-vllm', '/opt/hyhal/bin/hy-smi\n', 120
        )
        pattern = r'^1\s+.*\s0%\s+0\.0%\s+Normal\s*$'
        support.require(
            re.search(pattern, smi.stdout, re.MULTILINE) is not None,
            'DCU1 did not remain idle during vLLM',
        )
    finally:
        remove_container(config, evidence, name, 'vllm')


def cleanup_remote(config: Config, evidence: support.Evidence, prefix: str) -> None:
    """Stop exact owned containers and daemon, then remove temporary roots."""
    script = f'''set -o errexit -o nounset -o pipefail
if [ -S {config.remote_docker_socket} ]; then
  ids="$(docker --host unix://{config.remote_docker_socket} ps -aq)"
  for id in $ids; do
    owner="$(docker --host unix://{config.remote_docker_socket} inspect "$id" --format '{{{{index .Config.Labels "{config.owner_label}"}}}}')"
    test "$owner" = {config.owner_value}
  done
  if [ -n "$ids" ]; then
    docker --host unix://{config.remote_docker_socket} rm --force $ids
  fi
fi
if [ -f {config.remote_docker_pid} ]; then
  pid="$(cat {config.remote_docker_pid})"
  case "$pid" in (*[!0-9]*|'') exit 41;; esac
  if [ -d "/proc/$pid" ]; then
    if [ "$(readlink -f "/proc/$pid/exe")" = /usr/bin/dockerd ]; then
      arguments="$(tr '\\0' '\\n' < "/proc/$pid/cmdline")"
      for expected in \
        --host=unix://{config.remote_docker_socket} \
        --data-root={config.remote_docker_data} \
        --exec-root={config.remote_docker_exec} \
        --pidfile={config.remote_docker_pid}; do
        printf '%s\n' "$arguments" | grep -Fqx -- "$expected"
      done
      kill -TERM "$pid"
      for _ in $(seq 1 120); do
        [ ! -d "/proc/$pid" ] && break
        sleep 1
      done
      test ! -d "/proc/$pid"
    else
      printf 'stale_reused_pid=%s\n' "$pid"
    fi
  fi
fi
python3 - <<'PY'
import shutil
import stat
import subprocess
from pathlib import Path

targets = [
    (Path({str(config.remote_root)!r}), Path('/data/gpustack-rust-worker')),
    (Path({str(config.remote_run_root)!r}), Path('/run')),
]
namespace_mount = Path({str(config.remote_docker_exec / 'netns/default')!r})
process_markers = (
    '--host=unix://' + {str(config.remote_docker_socket)!r},
    '--data-root=' + {str(config.remote_docker_data)!r},
    '--exec-root=' + {str(config.remote_docker_exec)!r},
)
matches = []
for command_path in Path('/proc').glob('[0-9]*/cmdline'):
    try:
        arguments = command_path.read_bytes().split(b'\\0')
    except (FileNotFoundError, PermissionError, ProcessLookupError):
        continue
    decoded = [item.decode(errors='replace') for item in arguments if item]
    if any(marker in decoded for marker in process_markers):
        matches.append((command_path.parent.name, decoded))
if matches:
    raise SystemExit(f'exact runtime processes remain: {{matches}}')
for target, parent in targets:
    if not target.exists() and not target.is_symlink():
        continue
    if target.is_symlink() or target.resolve() != target:
        raise SystemExit(f'unsafe cleanup target: {{target}}')
    if target.parent != parent or target == parent:
        raise SystemExit(f'cleanup target escaped parent: {{target}}')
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
if unexpected or len(mounts) > 1:
    raise SystemExit(f'unexpected or ambiguous cleanup mount: {{unexpected}}')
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
for target, _ in targets:
    if target.exists() or target.is_symlink():
        shutil.rmtree(target)
print('remote_trees_removed=true')
PY
'''
    evidence_remote(config, evidence, prefix, script, timeout=600)


def execute(args: argparse.Namespace) -> int:
    """Run the authorized diagnostic and always converge through cleanup."""
    config = Config()
    evidence = support.Evidence(args.evidence)
    state: Dict[str, Any] = {'window_entered': False}
    status = 'FAIL'
    failed_step = 'validation'
    exit_code = 1
    authorization_valid = False
    try:
        authorization = validate_inputs(
            config,
            args.expected_head,
            args.preflight,
            args.preflight_sha,
            args.authorization,
        )
        authorization_valid = True
        evidence.json(
            'authorization-identity.json',
            {
                'nonce_sha256': hashlib.sha256(
                    authorization['nonce'].encode('utf-8')
                ).hexdigest(),
                'stage': config.authorization_stage,
            },
        )
        failed_step = 'pre_mutation_gate'
        remote_pre_mutation_gate(config, evidence, args.preflight)
        failed_step = 'prepare_remote'
        state['window_entered'] = True
        evidence.json('state.json', state)
        prepare_remote(config, evidence)
        failed_step = 'start_docker'
        start_docker(config, evidence)
        failed_step = 'metadata'
        metadata_phase(config, evidence)
        failed_step = 'torch_triton'
        torch_triton_phase(config, evidence)
        failed_step = 'rmsnorm'
        rmsnorm_phase(config, evidence)
        failed_step = 'vllm'
        vllm_phase(config, evidence)
        status = 'PASS'
        failed_step = 'none'
        exit_code = 0
    except Exception as error:
        evidence.text('failure.txt', f'{type(error).__name__}: {error}\n')
    finally:
        if state['window_entered']:
            try:
                cleanup_remote(config, evidence, 'automatic-cleanup')
            except Exception as error:
                status = 'FAIL'
                exit_code = 1
                evidence.text(
                    'cleanup-failure.txt', f'{type(error).__name__}: {error}\n'
                )
        if authorization_valid:
            try:
                os.unlink(args.authorization)
                evidence.text('authorization-retired.txt', 'retired=true\n')
            except OSError as error:
                status = 'FAIL'
                exit_code = 1
                evidence.text(
                    'authorization-retirement-failure.txt',
                    f'{type(error).__name__}: {error}\n',
                )
        evidence.text(
            'result.txt',
            f'status={status}\n'
            'stage=M8-ACC.5H-Z100L-gfx906-runner-diagnostic\n'
            f'failed_step={failed_step}\n'
            f'window_entered={int(state["window_entered"])}\n',
        )
        manifest_sha = evidence.seal()
        print(f'diagnostic_status={status}')
        print(f'evidence={evidence.path}')
        print(f'manifest_sha256={manifest_sha}')
    return exit_code


def cleanup_command(args: argparse.Namespace) -> int:
    """Run an idempotent exact cleanup with its own evidence chain."""
    config = Config()
    evidence = support.Evidence(args.evidence)
    status = 'FAIL'
    try:
        cleanup_remote(config, evidence, 'manual-cleanup')
        status = 'PASS'
        return_code = 0
    except Exception as error:
        evidence.text('failure.txt', f'{type(error).__name__}: {error}\n')
        return_code = 1
    finally:
        evidence.text('result.txt', f'status={status}\nstage=Z100L-source-cleanup\n')
        manifest_sha = evidence.seal()
        print(f'cleanup_status={status}')
        print(f'evidence={evidence.path}')
        print(f'manifest_sha256={manifest_sha}')
    return return_code


def post_audit(args: argparse.Namespace) -> int:
    """Prove temporary resources are gone and both DCUs are idle."""
    config = Config()
    evidence = support.Evidence(args.evidence)
    status = 'FAIL'
    try:
        support.verify_manifest(args.preflight, args.preflight_sha)
        script = f'''set -o errexit -o nounset -o pipefail
test ! -e {config.remote_root} && test ! -L {config.remote_root}
test ! -e {config.remote_run_root} && test ! -L {config.remote_run_root}
test -z "$(docker ps -aq --filter label={config.owner_label}={config.owner_value})"
test -z "$(pgrep -af '[d]ockerd.*z100l-source-diagnostic|[v]llm.*{config.served_model_name}')"
test -z "$(ss -lnt 'sport = :{config.vllm_port}' | tail -n +2)"
test -z "$(pgrep -af '[d]ockerd.*dtk26.04-z100l-source-build/docker-data')"
test "$(awk -v p='{config.remote_docker_data}' '$5 == p || index($5, p "/") == 1 {{ count++ }} END {{ print count + 0 }}' /proc/self/mountinfo)" = 0
test -d {config.remote_cache} && test ! -L {config.remote_cache}
test "$(readlink -f {config.remote_cache})" = {config.remote_cache}
test "$(stat -c '%a:%u' {config.remote_cache})" = 710:0
test -f {config.remote_docker_data}/image/overlay2/imagedb/content/sha256/{config.image_id.split(':', 1)[1]}
printf 'runtime_absent=true\n'
/opt/hyhal/bin/hy-smi
'''
        result = evidence_remote(config, evidence, 'remote-post-audit', script, 180)
        for index in (0, 1):
            pattern = rf'^{index}\s+.*\s0%\s+0\.0%\s+Normal\s*$'
            support.require(
                re.search(pattern, result.stdout, re.MULTILINE) is not None,
                f'DCU{index} is not idle after cleanup',
            )
        snapshot = evidence_remote(
            config,
            evidence,
            'main-docker-post-audit',
            '''set -o errexit -o nounset -o pipefail
printf '[containers]\n'
docker ps -aq --no-trunc | sort
printf '[images]\n'
docker image ls -q --no-trunc | sort -u
''',
            120,
        )
        baseline = (args.preflight / 'main-docker-baseline.stdout').read_text(
            encoding='utf-8'
        )
        support.require(snapshot.stdout == baseline, 'main Docker identity drifted')
        status = 'PASS'
        return_code = 0
    except Exception as error:
        evidence.text('failure.txt', f'{type(error).__name__}: {error}\n')
        return_code = 1
    finally:
        evidence.text('result.txt', f'status={status}\nstage=Z100L-source-post-audit\n')
        manifest_sha = evidence.seal()
        print(f'post_audit_status={status}')
        print(f'evidence={evidence.path}')
        print(f'manifest_sha256={manifest_sha}')
    return return_code


def build_parser() -> argparse.ArgumentParser:
    """Build the explicit subcommand surface."""
    parser = argparse.ArgumentParser()
    subcommands = parser.add_subparsers(dest='command', required=True)
    subcommands.add_parser('plan')

    execute_parser = subcommands.add_parser('execute')
    execute_parser.add_argument('--expected-head', required=True)
    execute_parser.add_argument('--preflight', required=True, type=Path)
    execute_parser.add_argument('--preflight-sha', required=True)
    execute_parser.add_argument('--authorization', required=True, type=Path)
    execute_parser.add_argument('--evidence', required=True, type=Path)

    cleanup_parser = subcommands.add_parser('cleanup')
    cleanup_parser.add_argument('--evidence', required=True, type=Path)

    audit_parser = subcommands.add_parser('post-audit')
    audit_parser.add_argument('--preflight', required=True, type=Path)
    audit_parser.add_argument('--preflight-sha', required=True)
    audit_parser.add_argument('--evidence', required=True, type=Path)
    return parser


def main() -> None:
    """Dispatch the selected diagnostic stage."""
    args = build_parser().parse_args()
    if args.command == 'plan':
        print(json.dumps(plan_value(Config()), indent=2, sort_keys=True))
        raise SystemExit(0)
    if args.command == 'execute':
        raise SystemExit(execute(args))
    if args.command == 'cleanup':
        raise SystemExit(cleanup_command(args))
    raise SystemExit(post_audit(args))


if __name__ == '__main__':
    main()
