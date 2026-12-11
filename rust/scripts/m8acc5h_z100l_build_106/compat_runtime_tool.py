"""Generate remote programs for the zero-device NumPy compatibility build."""

import shlex
from typing import List

import attention_stride_overlay
import compat_plan
from compat_config import CompatConfig


def shell_join(arguments: List[str]) -> str:
    """Render one argv list without shell interpolation."""
    return shlex.join(arguments)


def docker_command(config: CompatConfig, *arguments: str) -> List[str]:
    """Address only the isolated Docker daemon."""
    return [
        'docker',
        f'--host=unix://{config.remote_docker_socket}',
        *arguments,
    ]


def audit_command(config: CompatConfig) -> str:
    """Return the zero-device package, ABI, CLI, and SBOM audit."""
    return f'''set -o errexit -o nounset -o pipefail
test -f /opt/gpustack-numpy-compat-audit/pip-check-base.txt
test -f /opt/gpustack-numpy-compat-audit/pip-check-candidate.txt
test -f /opt/gpustack-numpy-compat-audit/pip-check-compare.py
python3 /opt/gpustack-numpy-compat-audit/pip-check-compare.py \
  /opt/gpustack-numpy-compat-audit/pip-check-base.txt \
  /opt/gpustack-numpy-compat-audit/pip-check-candidate.txt
cp /opt/gpustack-numpy-compat-audit/pip-check-compare.py \
  /artifacts/pip-check-compare.py
cp /opt/gpustack-numpy-compat-audit/pip-check-base.txt \
  /artifacts/pip-check-base.txt
cp /opt/gpustack-numpy-compat-audit/pip-check-base.exit \
  /artifacts/pip-check-base.exit
cp /opt/gpustack-numpy-compat-audit/pip-check-candidate.txt \
  /artifacts/pip-check-candidate.txt
cp /opt/gpustack-numpy-compat-audit/pip-check-candidate.exit \
  /artifacts/pip-check-candidate.exit
cp /opt/gpustack-numpy-compat-audit/removed-distributions.txt \
  /artifacts/removed-distributions.txt
vllm --help > /artifacts/vllm-help.txt
python3 -m pip list --format=json > /artifacts/python-packages.json
sha256sum /opt/gpustack-z100-vllm/requirements/common.txt \
  > /artifacts/runtime-requirements.sha256
cp /opt/gpustack-z100-vllm/requirements/common.txt \
  /artifacts/runtime-requirements.txt
test "$(sha256sum /opt/gpustack-z100-vllm/{config.attention_overlay_target} | cut -d' ' -f1)" = \
  {config.attention_overlay_patched_sha256}
sha256sum /opt/gpustack-z100-vllm/{config.attention_overlay_target} \
  > /artifacts/attention-overlay-target.sha256
python3 - <<'PY' > /artifacts/runtime-versions.json
import importlib.metadata
import json

import cv2
import numpy
import torch
import triton
import vllm

try:
    cupy_version = importlib.metadata.version('cupy-cuda12x')
except importlib.metadata.PackageNotFoundError:
    cupy_version = None
if cupy_version is not None:
    raise SystemExit(f'NVIDIA CuPy distribution remains installed: {{cupy_version}}')
tensor = torch.tensor([1.25, 2.5], dtype=torch.float32)
array = tensor.numpy()
round_trip = torch.from_numpy(array)
if not torch.equal(tensor, round_trip):
    raise SystemExit('Torch and NumPy round trip failed')
if numpy.__version__ != '1.26.4':
    raise SystemExit('NumPy version drifted')
if cv2.__version__ != '4.11.0':
    raise SystemExit('OpenCV version drifted')
print(
    json.dumps(
        {{
            'cv2': cv2.__version__,
            'numpy': numpy.__version__,
            'opencv_distribution': importlib.metadata.version(
                'opencv-python-headless'
            ),
            'torch': torch.__version__,
            'torch_numpy_round_trip': True,
            'triton': triton.__version__,
            'vllm': vllm.__version__,
            'vllm_distribution': importlib.metadata.version('vllm'),
            'removed_cupy_cuda12x': True,
            'attention_overlay_target_sha256': (
                '{config.attention_overlay_patched_sha256}'
            ),
        }},
        indent=2,
        sort_keys=True,
    )
)
PY
python3 - <<'PY' > /artifacts/sbom.spdx.json
import importlib.metadata
import json
import re

packages = []
relationships = []
for distribution in sorted(
    importlib.metadata.distributions(),
    key=lambda item: (item.metadata.get('Name') or '').lower(),
):
    name = distribution.metadata.get('Name') or 'unknown'
    spdx_id = 'SPDXRef-Package-' + re.sub(r'[^A-Za-z0-9.-]', '-', name)
    packages.append(
        {{
            'SPDXID': spdx_id,
            'name': name,
            'versionInfo': distribution.version,
            'downloadLocation': 'NOASSERTION',
            'filesAnalyzed': False,
            'licenseConcluded': 'NOASSERTION',
            'licenseDeclared': distribution.metadata.get('License')
            or 'NOASSERTION',
            'copyrightText': 'NOASSERTION',
        }}
    )
    relationships.append(
        {{
            'spdxElementId': 'SPDXRef-DOCUMENT',
            'relationshipType': 'DESCRIBES',
            'relatedSpdxElement': spdx_id,
        }}
    )
document = {{
    'spdxVersion': 'SPDX-2.3',
    'dataLicense': 'CC0-1.0',
    'SPDXID': 'SPDXRef-DOCUMENT',
    'name': 'gpustack-z100l-vllm-gfx906-numpy1',
    'documentNamespace': 'urn:gpustack:z100l:{config.source_commit}:numpy1',
    'creationInfo': {{
        'creators': ['Tool: gpustack-rust-worker-compat-build'],
        'created': '1970-01-01T00:00:00Z',
    }},
    'packages': packages,
    'relationships': relationships,
}}
print(json.dumps(document, indent=2, sort_keys=True))
PY
printf 'compatibility_audit=PASS\n'
'''


def build_script(config: CompatConfig) -> str:
    """Download two fixed wheels and build the layer with Docker offline."""
    root = str(config.remote_root)
    build = str(config.remote_build)
    build_temp = str(config.remote_build_temp)
    context = str(config.remote_build_context)
    artifacts = str(config.remote_build_artifacts)
    run_root = str(config.remote_run_root)
    docker_exec = str(config.remote_docker_exec)
    docker_socket = str(config.remote_docker_socket)
    source_build = str(config.accepted_source_build)
    wheelhouse = f'{context}/wheelhouse'
    overlay_work = f'{build_temp}/attention-overlay-work'
    overlay_artifact = f'{artifacts}/vllm-attention-segment-stride.patch'
    overlay_target = f'{context}/attention-overlay-target.py'
    overlay_text = attention_stride_overlay.read_overlay(config)
    dockerfile = compat_plan.dockerfile(config)
    dependency_patch = compat_plan.patch_script(config)
    image_audit = compat_plan.image_audit_script()
    pip_check_snapshot = compat_plan.pip_check_snapshot_script()
    pip_check_compare = compat_plan.pip_check_compare_script(config)
    dockerd = shell_join(compat_plan.isolated_dockerd_command(config))
    build_argv = shell_join(compat_plan.build_command(config))
    inspect_base = shell_join(
        docker_command(
            config,
            'image',
            'inspect',
            '--format',
            '{{.Id}}',
            config.accepted_base_image,
        )
    )
    inspect_output = shell_join(
        docker_command(
            config,
            'image',
            'inspect',
            '--format',
            '{{.Id}}|{{.Architecture}}|{{.Os}}',
            config.output_image,
        )
    )
    inspect_json = shell_join(
        docker_command(config, 'image', 'inspect', config.output_image)
    )
    history = shell_join(
        docker_command(config, 'history', '--no-trunc', config.output_image)
    )
    audit = shell_join(
        docker_command(
            config,
            'run',
            '--rm',
            '--name',
            config.build_container_name,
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
            f'type=bind,src={artifacts},dst=/artifacts',
            '--entrypoint=/bin/bash',
            config.output_image,
            '-lc',
            audit_command(config),
        )
    )
    wheel_downloads = []
    for wheel in config.wheels:
        target = f'{wheelhouse}/{wheel["filename"]}'
        wheel_downloads.append(
            f'''curl --fail --location --show-error --connect-timeout 30 \\
  --max-time 900 --retry 8 --retry-all-errors --retry-delay 3 \\
  --output {shlex.quote(target)} {shlex.quote(str(wheel['url']))}
test "$(stat -c %s {shlex.quote(target)})" = {wheel['bytes']}
test "$(sha256sum {shlex.quote(target)} | cut -d' ' -f1)" = \
  {shlex.quote(str(wheel['sha256']))}'''
        )
    download_script = '\n'.join(wheel_downloads)
    accepted_artifact_checks = '\n'.join(
        f'''test "$(sha256sum {shlex.quote(source_build + '/' + name)} | cut -d' ' -f1)" = \\
  {shlex.quote(digest)}'''
        for name, digest in config.accepted_source_artifact_hashes.items()
    )
    return f'''set -o errexit -o nounset -o pipefail
umask 077

fail() {{ printf 'STOP: %s\n' "$*" >&2; exit 1; }}

test "$(hostname)" = {shlex.quote(config.hygon_hostname)}
test "$(git -C {shlex.quote(str(config.source_root))} rev-parse HEAD)" = \
  {shlex.quote(config.source_commit)}
test -z "$(git -C {shlex.quote(str(config.source_root))} status --porcelain)"
test "$(sha256sum {shlex.quote(str(config.requirements_common))} | cut -d' ' -f1)" = \
  {shlex.quote(config.requirements_common_sha256)}
test -d {shlex.quote(source_build)} && test ! -L {shlex.quote(source_build)}
test -f {shlex.quote(source_build + '/.complete')}
{accepted_artifact_checks}
test "$(tr -d '\\r\\n' < {shlex.quote(source_build + '/image-identity.txt')} | cut -d'|' -f1)" = \
  {shlex.quote(config.accepted_base_image_id)}
for path in {shlex.quote(root)} {shlex.quote(run_root)}; do
  test ! -e "$path" && test ! -L "$path"
done
test -d {shlex.quote(str(config.remote_cache))} && \
  test ! -L {shlex.quote(str(config.remote_cache))}
test "$(stat -c '%a:%u:%g' {shlex.quote(str(config.remote_cache))})" = '710:0:0'
available_before="$(df -B1 --output=avail /data | tail -n 1 | tr -d ' ')"
test "$available_before" -ge {config.minimum_data_available_bytes} || \
  fail 'compatibility build space is below gate'

install -d -m 0700 {shlex.quote(root)} {shlex.quote(build_temp)} \
  {shlex.quote(context)} {shlex.quote(wheelhouse)} {shlex.quote(artifacts)} \
  {shlex.quote(run_root)} {shlex.quote(docker_exec)}
{download_script}
(cd {shlex.quote(wheelhouse)} && sha256sum * > {shlex.quote(artifacts + '/wheelhouse.sha256')})
cat > {shlex.quote(overlay_artifact)} <<'ATTENTION_OVERLAY_EOF'
{overlay_text}ATTENTION_OVERLAY_EOF
test "$(sha256sum {shlex.quote(overlay_artifact)} | cut -d' ' -f1)" = \
  {shlex.quote(config.attention_overlay_sha256)}
install -d -m 0700 \
  {shlex.quote(overlay_work + '/' + str(config.attention_overlay_target.parent))}
cp -- \
  {shlex.quote(str(config.source_root / config.attention_overlay_target))} \
  {shlex.quote(overlay_work + '/' + str(config.attention_overlay_target))}
test "$(sha256sum {shlex.quote(overlay_work + '/' + str(config.attention_overlay_target))} | cut -d' ' -f1)" = \
  {shlex.quote(config.attention_overlay_source_sha256)}
patch --batch --fuzz=0 --dry-run -p1 -d {shlex.quote(overlay_work)} \
  < {shlex.quote(overlay_artifact)}
patch --batch --fuzz=0 -p1 -d {shlex.quote(overlay_work)} \
  < {shlex.quote(overlay_artifact)}
test "$(sha256sum {shlex.quote(overlay_work + '/' + str(config.attention_overlay_target))} | cut -d' ' -f1)" = \
  {shlex.quote(config.attention_overlay_patched_sha256)}
cp -- {shlex.quote(overlay_work + '/' + str(config.attention_overlay_target))} \
  {shlex.quote(overlay_target)}
cp -- {shlex.quote(overlay_target)} \
  {shlex.quote(artifacts + '/attention-overlay-target.py')}
test "$(sha256sum {shlex.quote(overlay_target)} | cut -d' ' -f1)" = \
  {shlex.quote(config.attention_overlay_patched_sha256)}
printf 'target=%s\nsource_sha256=%s\npatch_sha256=%s\npatched_sha256=%s\n' \
  {shlex.quote(str(config.attention_overlay_target))} \
  {shlex.quote(config.attention_overlay_source_sha256)} \
  {shlex.quote(config.attention_overlay_sha256)} \
  {shlex.quote(config.attention_overlay_patched_sha256)} \
  > {shlex.quote(artifacts + '/attention-overlay-identity.txt')}
rm -rf --one-file-system -- {shlex.quote(overlay_work)}
cat > {shlex.quote(context + '/Dockerfile')} <<'DOCKERFILE_EOF'
{dockerfile}DOCKERFILE_EOF
cat > {shlex.quote(context + '/patch-runtime-requirements.py')} <<'PATCH_EOF'
{dependency_patch}PATCH_EOF
cat > {shlex.quote(context + '/image-audit.py')} <<'AUDIT_EOF'
{image_audit}AUDIT_EOF
cat > {shlex.quote(context + '/pip-check-snapshot.py')} <<'PIP_CHECK_EOF'
{pip_check_snapshot}PIP_CHECK_EOF
cat > {shlex.quote(context + '/pip-check-compare.py')} <<'PIP_COMPARE_EOF'
{pip_check_compare}PIP_COMPARE_EOF
cp -- {shlex.quote(context + '/Dockerfile')} {shlex.quote(artifacts + '/Dockerfile')}
cp -- {shlex.quote(context + '/patch-runtime-requirements.py')} \
  {shlex.quote(artifacts + '/patch-runtime-requirements.py')}
cp -- {shlex.quote(context + '/image-audit.py')} \
  {shlex.quote(artifacts + '/image-audit.py')}
cp -- {shlex.quote(context + '/pip-check-snapshot.py')} \
  {shlex.quote(artifacts + '/pip-check-snapshot.py')}
cp -- {shlex.quote(context + '/pip-check-compare.py')} \
  {shlex.quote(artifacts + '/pip-check-compare.py')}

{dockerd} > {shlex.quote(run_root + '/dockerd.log')} 2>&1 &
launcher_pid=$!
for _ in $(seq 1 120); do
  [ -S {shlex.quote(docker_socket)} ] && \
    {shell_join(docker_command(config, 'info'))} >/dev/null 2>&1 && break
  kill -0 "$launcher_pid" 2>/dev/null || fail 'isolated dockerd exited'
  sleep 1
done
[ -S {shlex.quote(docker_socket)} ] || fail 'isolated Docker socket did not appear'
base_image_id="$({inspect_base})"
test "$base_image_id" = {shlex.quote(config.accepted_base_image_id)} || \
  fail 'accepted base image ID drifted'
if {shell_join(docker_command(config, 'image', 'inspect', config.output_image))} \
  >/dev/null 2>&1; then
  fail 'compatibility output image already exists'
fi

{build_argv}
output_identity="$({inspect_output})"
case "$output_identity" in sha256:*'|amd64|linux') ;; *) fail 'output image identity is invalid' ;; esac
printf '%s\n' "$base_image_id" > {shlex.quote(artifacts + '/base-image-id.txt')}
printf '%s\n' "$output_identity" > {shlex.quote(artifacts + '/image-identity.txt')}
{inspect_json} > {shlex.quote(artifacts + '/image-inspect.json')}
{history} > {shlex.quote(artifacts + '/image-history.txt')}
{audit}

(cd {shlex.quote(artifacts)} && \
  find . -maxdepth 1 -type f ! -name artifact-files.sha256 \
    ! -name .complete -printf '%f\\0' | LC_ALL=C sort -z | \
    xargs -0 sha256sum > artifact-files.sha256)
printf 'complete\n' > {shlex.quote(artifacts + '/.complete')}
chmod -R go-rwx {shlex.quote(artifacts)}
mv -- {shlex.quote(artifacts)} {shlex.quote(build)}
(cd {shlex.quote(build)} && sha256sum -c artifact-files.sha256)
available_after="$(df -B1 --output=avail /data | tail -n 1 | tr -d ' ')"
test "$available_after" -ge {config.minimum_post_build_available_bytes} || \
  fail 'post-build space is below gate'
printf 'output_image_identity=%s\n' "$output_identity"
printf 'post_build_available_bytes=%s\n' "$available_after"
printf 'numpy1_attention_overlay_build=PASS\n'
'''


def cleanup_script(config: CompatConfig, keep_output: bool) -> str:
    """Stop the isolated daemon and remove only owned incomplete state."""
    socket = shlex.quote(str(config.remote_docker_socket))
    run_root = shlex.quote(str(config.remote_run_root))
    root = shlex.quote(str(config.remote_root))
    build = shlex.quote(str(config.remote_build))
    build_temp = shlex.quote(str(config.remote_build_temp))
    pidfile = shlex.quote(str(config.remote_docker_pid))
    inspect_label = shell_join(
        docker_command(
            config,
            'image',
            'inspect',
            '--format',
            f'{{{{index .Config.Labels "{config.owner_label}"}}}}',
            config.output_image,
        )
    )
    remove_output = ''
    if not keep_output:
        remove_output = f'''if {shell_join(docker_command(config, 'image', 'inspect', config.output_image))} >/dev/null 2>&1; then
  test "$({inspect_label})" = {shlex.quote(config.owner_value)}
  {shell_join(docker_command(config, 'image', 'rm', config.output_image))}
fi'''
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
    owned_containers = shell_join(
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
  ids="$({owned_containers})"
  if [ -n "$ids" ]; then
    {shell_join(docker_command(config, 'rm', '-f'))} $ids
  fi
  {remove_output}
fi

if [ -f {pidfile} ]; then
  pid="$(cat {pidfile})"
  case "$pid" in (*[!0-9]*|'') printf 'STOP: invalid dockerd PID\n' >&2; exit 1;; esac
  if kill -0 "$pid" 2>/dev/null; then
    test "$(readlink -f "/proc/$pid/exe")" = \
      "$(readlink -f "$(command -v dockerd)")"
    argv="$(tr '\\0' '\\n' < "/proc/$pid/cmdline")"
{expected_checks}
    kill -TERM "$pid"
    for _ in $(seq 1 60); do
      kill -0 "$pid" 2>/dev/null || break
      sleep 1
    done
    kill -0 "$pid" 2>/dev/null && \
      {{ printf 'STOP: dockerd did not stop\n' >&2; exit 1; }}
  fi
fi
test "$(pgrep -af '[d]ockerd.*z100l-numpy1-attention-overlay|[d]ocker build.*z100l-numpy1-attention-overlay' | wc -l)" -eq 0

owned_mounts="$(findmnt -rn -o TARGET | awk -v root={run_root} \
  '$0 == root || index($0, root "/") == 1')"
if [ -n "$owned_mounts" ]; then
  while IFS= read -r target; do
    case "$target" in
      {run_root}/docker-exec/netns/*) umount "$target" ;;
      *) printf 'STOP: unexpected owned mount: %s\n' "$target" >&2; exit 1 ;;
    esac
  done < <(printf '%s\n' "$owned_mounts" | sort -r)
fi
test "$(findmnt -rn -o TARGET | awk -v root={run_root} \
  '$0 == root || index($0, root "/") == 1' | wc -l)" -eq 0

for path in {run_root} {build_temp}; do
  if [ -e "$path" ] || [ -L "$path" ]; then
    test -d "$path" && test ! -L "$path"
    case "$(readlink -f "$path")" in
      {run_root}|{build_temp}) ;;
      *) printf 'STOP: cleanup path escaped: %s\n' "$path" >&2; exit 1 ;;
    esac
    test "$(findmnt -rn -o TARGET | awk -v root="$path" \
      '$0 == root || index($0, root "/") == 1' | wc -l)" -eq 0
    rm -rf --one-file-system -- "$path"
  fi
done
if [ -e {build} ] || [ -L {build} ]; then
  test -d {build} && test ! -L {build}
  if [ ! -f {build}/.complete ]; then
    rm -rf --one-file-system -- {build}
  fi
fi
if [ -d {root} ] && [ ! -e {build}/.complete ]; then
  test ! -L {root}
  test "$(readlink -f {root})" = {root}
  rm -rf --one-file-system -- {root}
fi
printf 'numpy1_attention_overlay_cleanup=PASS\n'
'''


def post_audit_script(config: CompatConfig, expect_complete: bool) -> str:
    """Verify persistent artifacts and all ephemeral isolation boundaries."""
    build = shlex.quote(str(config.remote_build))
    complete = (
        f'''test -d {build} && test ! -L {build}
test -f {build}/.complete
(cd {build} && sha256sum -c artifact-files.sha256)
test -s {build}/sbom.spdx.json
test -s {build}/runtime-versions.json
test -f {build}/pip-check-base.txt
test -f {build}/pip-check-candidate.txt
test -f {build}/pip-check-compare.py
python3 {build}/pip-check-compare.py \
  {build}/pip-check-base.txt {build}/pip-check-candidate.txt
test -s {build}/pip-check-base.exit
test -s {build}/pip-check-candidate.exit
test -s {build}/removed-distributions.txt
test -s {build}/image-identity.txt
test -s {build}/attention-overlay-identity.txt
test -s {build}/attention-overlay-target.py
test -s {build}/attention-overlay-target.sha256
test -s {build}/vllm-attention-segment-stride.patch
test "$(sha256sum {build}/attention-overlay-target.py | cut -d' ' -f1)" = \
  {config.attention_overlay_patched_sha256}
test "$(sha256sum {build}/vllm-attention-segment-stride.patch | cut -d' ' -f1)" = \
  {config.attention_overlay_sha256}'''
        if expect_complete
        else f'test ! -e {shlex.quote(str(config.remote_root))} && test ! -L {shlex.quote(str(config.remote_root))}'
    )
    return f'''set -o errexit -o nounset -o pipefail
test "$(pgrep -af '[d]ockerd.*z100l-numpy1-attention-overlay|[d]ocker build.*z100l-numpy1-attention-overlay' | wc -l)" -eq 0
test ! -e {shlex.quote(str(config.remote_run_root))}
test ! -e {shlex.quote(str(config.remote_build_temp))}
test "$(findmnt -rn -o TARGET | awk -v root={shlex.quote(str(config.remote_root))} \
  '$0 == root || index($0, root "/") == 1' | wc -l)" -eq 0
{complete}
test -d {shlex.quote(str(config.remote_cache))}
test ! -L {shlex.quote(str(config.remote_cache))}
test "$(stat -c '%a:%u:%g' {shlex.quote(str(config.remote_cache))})" = '710:0:0'
printf 'numpy1_attention_overlay_state={'present' if expect_complete else 'absent'}\n'
printf 'numpy1_attention_overlay_post_audit=PASS\n'
'''
