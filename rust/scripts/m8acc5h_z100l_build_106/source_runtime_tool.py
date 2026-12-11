"""Generate remote programs for the offline gfx906 source-build window."""

import shlex
from typing import List

import attention_stride_overlay
import build_plan
from config import Config
import runtime_tool


def shell_join(arguments: List[str]) -> str:
    """Render one argv list without interpolating its values."""
    return shlex.join(arguments)


def docker_command(config: Config, *arguments: str) -> List[str]:
    """Address only the isolated Docker daemon."""
    return [
        'docker',
        f'--host=unix://{config.remote_docker_socket}',
        *arguments,
    ]


def audit_command(config: Config) -> str:
    """Return the in-image package, ELF, architecture, and SBOM audit."""
    return f'''set -o errexit -o nounset -o pipefail
command -v file >/dev/null
command -v readelf >/dev/null
test "$(command -v vllm)" = /usr/local/bin/vllm
python3 - <<'PY'
import importlib.metadata
import typing
import typing_extensions

import torchvision
import torchvision.ops
from torchvision.transforms import InterpolationMode

names = ('Never', 'Self', 'Required', 'NotRequired', 'assert_never')
for name in names:
    if getattr(typing, name) is not getattr(typing_extensions, name):
        raise SystemExit(f'typing compatibility identity drifted: {{name}}')

if torchvision.__version__ != '0.0.0+shim' or torchvision.__shim__ is not True:
    raise SystemExit('text-only torchvision shim identity drifted')
if int(InterpolationMode.BICUBIC) != 3:
    raise SystemExit('text-only torchvision import surface drifted')
forbidden_distributions = {'torchvision', 'torchaudio'}
if any(
    (distribution.metadata.get('Name') or '').lower() in forbidden_distributions
    for distribution in importlib.metadata.distributions()
):
    raise SystemExit('binary Torch extension distribution remains installed')
try:
    torchvision.ops.nms()
except NotImplementedError:
    pass
else:
    raise SystemExit('text-only torchvision shim enabled a multimodal operation')
PY
vllm --help > /artifacts/vllm-help.txt
python3 -m pip list --format=json > /artifacts/python-packages.json
python3 - <<'PY' > /artifacts/sbom.spdx.json
import importlib.metadata
import json
import re

packages = []
relationships = []
for index, distribution in enumerate(
    sorted(importlib.metadata.distributions(), key=lambda item: item.metadata['Name'].lower())
):
    name = distribution.metadata['Name']
    version = distribution.version
    spdx_id = 'SPDXRef-Package-' + re.sub(r'[^A-Za-z0-9.-]', '-', name)
    packages.append(
        {{
            'SPDXID': spdx_id,
            'name': name,
            'versionInfo': version,
            'downloadLocation': 'NOASSERTION',
            'filesAnalyzed': False,
            'licenseConcluded': 'NOASSERTION',
            'licenseDeclared': distribution.metadata.get('License') or 'NOASSERTION',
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
    'name': 'gpustack-z100l-vllm-gfx906',
    'documentNamespace': 'urn:gpustack:z100l:{config.source_commit}',
    'creationInfo': {{
        'creators': ['Tool: gpustack-rust-worker-source-build'],
        'created': '1970-01-01T00:00:00Z',
    }},
    'packages': packages,
    'relationships': relationships,
}}
print(json.dumps(document, indent=2, sort_keys=True))
PY
python3 - <<'PY' > /artifacts/runtime-versions.json
import importlib.metadata
import json
from pathlib import Path

import torch
import triton
import vllm

source_root = Path('/opt/gpustack-z100-vllm')
module_path = Path(vllm.__file__).resolve()
distribution = importlib.metadata.distribution('vllm')
metadata_root = Path(distribution.locate_file('')).resolve()
if source_root not in module_path.parents:
    raise SystemExit(f'vLLM module escapes source root: {{module_path}}')
if metadata_root != source_root:
    raise SystemExit(f'vLLM metadata escapes source root: {{metadata_root}}')

print(
    json.dumps(
        {{
            'torch': torch.__version__,
            'triton': triton.__version__,
            'vllm': vllm.__version__,
            'vllm_distribution': distribution.version,
            'vllm_metadata_root': str(metadata_root),
            'vllm_module_path': str(module_path),
        }},
        indent=2,
        sort_keys=True,
    )
)
PY
find /opt/gpustack-z100-vllm/vllm /opt/triton-gfx906 \
  -type f -name '*.so' -print | LC_ALL=C sort > /artifacts/elf-files.txt
test -s /artifacts/elf-files.txt
: > /artifacts/elf-sha256.txt
: > /artifacts/elf-file.txt
: > /artifacts/elf-headers.txt
: > /artifacts/gfx906-files.txt
while IFS= read -r path; do
  sha256sum "$path" >> /artifacts/elf-sha256.txt
  file "$path" >> /artifacts/elf-file.txt
  printf '===== %s =====\n' "$path" >> /artifacts/elf-headers.txt
  readelf -h "$path" >> /artifacts/elf-headers.txt
  if grep -aFq gfx906 "$path"; then
    printf '%s\n' "$path" >> /artifacts/gfx906-files.txt
  fi
done < /artifacts/elf-files.txt
test -s /artifacts/gfx906-files.txt
printf 'elf_count=%s\n' "$(wc -l < /artifacts/elf-files.txt | tr -d ' ')"
printf 'gfx906_elf_count=%s\n' "$(wc -l < /artifacts/gfx906-files.txt | tr -d ' ')"
printf 'image_audit=PASS\n'
'''


def context_manifest_python() -> str:
    """Return a deterministic regular-file and safe-symlink manifest generator."""
    return r'''import hashlib
import os
import sys
from pathlib import Path

root = Path(sys.argv[1]).resolve()
output = Path(sys.argv[2])
lines = []
for path in sorted(root.rglob('*'), key=lambda item: item.as_posix()):
    relative = path.relative_to(root).as_posix()
    if path.is_symlink():
        target = os.readlink(path)
        resolved = (path.parent / target).resolve()
        try:
            resolved.relative_to(root)
        except ValueError as error:
            raise SystemExit(f'context symlink escapes: {relative}') from error
        digest = hashlib.sha256(b'LINK\0' + target.encode()).hexdigest()
        lines.append(f'{digest}  LINK:{relative}->{target}')
    elif path.is_file():
        digest = hashlib.sha256()
        with path.open('rb') as stream:
            for block in iter(lambda: stream.read(1024 * 1024), b''):
                digest.update(block)
        lines.append(f'{digest.hexdigest()}  FILE:{relative}')
output.write_text('\n'.join(lines) + '\n', encoding='utf-8')
'''


def source_build_script(config: Config) -> str:
    """Build and package the fixed source with no Docker-build network."""
    source = str(config.source_root)
    lock = str(config.remote_lock)
    build = str(config.remote_build)
    build_temp = str(config.remote_build_temp)
    context = str(config.remote_build_context)
    artifacts = str(config.remote_build_artifacts)
    run_root = str(config.remote_run_root)
    docker_data = str(config.remote_docker_data)
    docker_exec = str(config.remote_docker_exec)
    docker_socket = str(config.remote_docker_socket)
    docker_pid = str(config.remote_docker_pid)
    triton_archive = f'{build_temp}/triton-source.tar.gz'
    triton_llvm_archive = f'{build_temp}/triton-llvm.tar.gz'
    triton_llvm_parts = f'{build_temp}/triton-llvm.parts'
    triton_kernels_archive = f'{build_temp}/triton-kernels-source.tar.gz'
    overlay_work = f'{build_temp}/attention-overlay-work'
    overlay_artifact = f'{artifacts}/vllm-attention-segment-stride.patch'
    overlay_target = f'{context}/attention-overlay-target.py'
    overlay_text = attention_stride_overlay.read_overlay(config)
    dockerfile = build_plan.dockerfile(config)
    build_argv = build_plan.build_command(config)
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
    inspect_id = shell_join(
        docker_command(
            config,
            'image',
            'inspect',
            '--format',
            '{{.Id}}',
            config.base_image_digest,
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
            '--pids-limit=4096',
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
    inspect_json = shell_join(
        docker_command(config, 'image', 'inspect', config.output_image)
    )
    history = shell_join(
        docker_command(config, 'history', '--no-trunc', config.output_image)
    )
    save = shell_join(docker_command(config, 'save', config.output_image))
    context_generator = context_manifest_python()
    return f'''set -o errexit -o nounset -o pipefail
umask 077

fail() {{ printf 'STOP: %s\n' "$*" >&2; exit 1; }}

# The archive endpoint is reliable per range but slow enough that one transfer
# exceeds the bounded window. Each verified range is independent, so a reset
# retries only that range and the final whole-file hash remains authoritative.
download_fixed_ranges() {{
  local url="$1"
  local target="$2"
  local parts_root="$3"
  local expected_bytes="$4"
  local expected_sha256="$5"
  local chunk_bytes="$6"
  local parallelism="$7"
  local part_count=$(( (expected_bytes + chunk_bytes - 1) / chunk_bytes ))
  local batch_start=0
  local index start end expected actual part pid failed
  local -a pids

  test ! -e "$target" && test ! -L "$target"
  test ! -e "$parts_root" && test ! -L "$parts_root"
  install -d -m 0700 "$parts_root"
  while [ "$batch_start" -lt "$part_count" ]; do
    pids=()
    index="$batch_start"
    while [ "$index" -lt "$part_count" ] && [ "$index" -lt $((batch_start + parallelism)) ]; do
      start=$((index * chunk_bytes))
      end=$((start + chunk_bytes - 1))
      if [ "$end" -ge "$expected_bytes" ]; then end=$((expected_bytes - 1)); fi
      expected=$((end - start + 1))
      part="$parts_root/part-$(printf '%03d' "$index")"
      (
        curl --fail --location --silent --show-error \
          --connect-timeout 30 --max-time 300 \
          --retry 10 --retry-all-errors --retry-delay 2 \
          --range "$start-$end" --output "$part" "$url"
        actual="$(stat -c %s "$part")"
        test "$actual" = "$expected"
      ) &
      pids+=("$!")
      index=$((index + 1))
    done
    failed=0
    for pid in "${{pids[@]}}"; do
      if ! wait "$pid"; then failed=1; fi
    done
    [ "$failed" = 0 ] || fail 'fixed archive range download failed'
    batch_start=$((batch_start + parallelism))
  done
  : > "$target"
  for part in "$parts_root"/part-*; do cat -- "$part" >> "$target"; done
  test "$(stat -c %s "$target")" = "$expected_bytes"
  test "$(sha256sum "$target" | cut -d' ' -f1)" = "$expected_sha256"
  test "$(readlink -f "$parts_root")" = "$parts_root"
  rm -rf --one-file-system -- "$parts_root"
}}

test "$(hostname)" = {shlex.quote(config.hygon_hostname)}
test "$(git -C {shlex.quote(source)} rev-parse HEAD)" = {shlex.quote(config.source_commit)}
test -z "$(git -C {shlex.quote(source)} status --porcelain)"
test -d {shlex.quote(lock)} && test ! -L {shlex.quote(lock)}
test "$(readlink -f {shlex.quote(lock)})" = {shlex.quote(lock)}
test -f {shlex.quote(lock + '/.complete')}
(cd {shlex.quote(lock)} && sha256sum -c lock-files.sha256)
(cd {shlex.quote(lock)} && sha256sum -c wheelhouse.sha256)
test "$(tr -d '\\r\\n' < {shlex.quote(lock + '/source-commit.txt')})" = {shlex.quote(config.source_commit)}
test "$(tr -d '\\r\\n' < {shlex.quote(lock + '/triton-commit.txt')})" = {shlex.quote(config.triton_commit)}
test "$(tr -d '\\r\\n' < {shlex.quote(lock + '/base-image-id.txt')})" = {shlex.quote(config.base_image_id)}
for path in {shlex.quote(build)} {shlex.quote(build_temp)} {shlex.quote(run_root)}; do
  test ! -e "$path" && test ! -L "$path"
done
available_before="$(df -B1 --output=avail /data | tail -n 1 | tr -d ' ')"
test "$available_before" -ge {config.minimum_post_lock_available_bytes} || fail 'build space is below gate'

install -d -m 0700 {shlex.quote(build_temp)} {shlex.quote(context)} {shlex.quote(artifacts)} {shlex.quote(run_root)}
install -d -m 0700 {shlex.quote(context + '/source')} {shlex.quote(context + '/triton-source')} {shlex.quote(context + '/triton-llvm')} {shlex.quote(context + '/triton-kernels-source')}
git -C {shlex.quote(source)} archive --format=tar {shlex.quote(config.source_commit)} | tar -xf - -C {shlex.quote(context + '/source')}
cp -al -- {shlex.quote(lock)} {shlex.quote(context + '/dependency-lock')}

cat > {shlex.quote(overlay_artifact)} <<'ATTENTION_OVERLAY_EOF'
{overlay_text}ATTENTION_OVERLAY_EOF
test "$(sha256sum {shlex.quote(overlay_artifact)} | cut -d' ' -f1)" = {shlex.quote(config.attention_overlay_sha256)}
install -d -m 0700 {shlex.quote(overlay_work + '/' + str(config.attention_overlay_target.parent))}
cp -- \
  {shlex.quote(context + '/source/' + str(config.attention_overlay_target))} \
  {shlex.quote(overlay_work + '/' + str(config.attention_overlay_target))}
test "$(sha256sum {shlex.quote(context + '/source/' + str(config.attention_overlay_target))} | cut -d' ' -f1)" = {shlex.quote(config.attention_overlay_source_sha256)}
test "$(sha256sum {shlex.quote(overlay_work + '/' + str(config.attention_overlay_target))} | cut -d' ' -f1)" = {shlex.quote(config.attention_overlay_source_sha256)}
patch --batch --fuzz=0 --dry-run -p1 -d {shlex.quote(overlay_work)} < {shlex.quote(overlay_artifact)}
patch --batch --fuzz=0 -p1 -d {shlex.quote(overlay_work)} < {shlex.quote(overlay_artifact)}
test "$(sha256sum {shlex.quote(overlay_work + '/' + str(config.attention_overlay_target))} | cut -d' ' -f1)" = {shlex.quote(config.attention_overlay_patched_sha256)}
cp -- {shlex.quote(overlay_work + '/' + str(config.attention_overlay_target))} {shlex.quote(overlay_target)}
test "$(sha256sum {shlex.quote(overlay_target)} | cut -d' ' -f1)" = {shlex.quote(config.attention_overlay_patched_sha256)}
printf 'target=%s\nsource_sha256=%s\npatch_sha256=%s\npatched_sha256=%s\n' \
  {shlex.quote(str(config.attention_overlay_target))} \
  {shlex.quote(config.attention_overlay_source_sha256)} \
  {shlex.quote(config.attention_overlay_sha256)} \
  {shlex.quote(config.attention_overlay_patched_sha256)} \
  > {shlex.quote(artifacts + '/attention-overlay-identity.txt')}
rm -rf --one-file-system -- {shlex.quote(overlay_work)}

curl --fail --location --show-error --connect-timeout 30 --max-time 600 --retry 5 --retry-all-errors --retry-delay 5 --output {shlex.quote(triton_archive)} {shlex.quote(config.triton_archive_url)}
test "$(stat -c %s {shlex.quote(triton_archive)})" = {config.triton_archive_bytes}
test "$(sha256sum {shlex.quote(triton_archive)} | cut -d' ' -f1)" = {shlex.quote(config.triton_archive_sha256)}
tar -xzf {shlex.quote(triton_archive)} --strip-components=1 -C {shlex.quote(context + '/triton-source')}
printf 'url=%s\nbytes=%s\nsha256=%s\ncommit=%s\n' \
  {shlex.quote(config.triton_archive_url)} \
  {config.triton_archive_bytes} \
  {shlex.quote(config.triton_archive_sha256)} \
  {shlex.quote(config.triton_commit)} \
  > {shlex.quote(artifacts + '/triton-archive.txt')}

download_fixed_ranges \
  {shlex.quote(config.triton_llvm_archive_url)} \
  {shlex.quote(triton_llvm_archive)} \
  {shlex.quote(triton_llvm_parts)} \
  {config.triton_llvm_archive_bytes} \
  {shlex.quote(config.triton_llvm_archive_sha256)} \
  {config.triton_llvm_chunk_bytes} \
  {config.triton_llvm_download_parallelism}
tar -xzf {shlex.quote(triton_llvm_archive)} --strip-components=1 -C {shlex.quote(context + '/triton-llvm')}
test -x {shlex.quote(context + '/triton-llvm/bin/llvm-config')}
test -f {shlex.quote(context + '/triton-llvm/lib/cmake/llvm/LLVMConfig.cmake')}
test -f {shlex.quote(context + '/triton-llvm/lib/cmake/lld/LLDConfig.cmake')}
printf 'url=%s\nbytes=%s\nsha256=%s\ncommit=%s\n' \
  {shlex.quote(config.triton_llvm_archive_url)} \
  {config.triton_llvm_archive_bytes} \
  {shlex.quote(config.triton_llvm_archive_sha256)} \
  {shlex.quote(config.triton_llvm_commit)} \
  > {shlex.quote(artifacts + '/triton-llvm-archive.txt')}

curl --fail --location --show-error --connect-timeout 30 --max-time 600 --retry 5 --retry-all-errors --retry-delay 5 --output {shlex.quote(triton_kernels_archive)} {shlex.quote(config.triton_kernels_archive_url)}
test "$(stat -c %s {shlex.quote(triton_kernels_archive)})" = {config.triton_kernels_archive_bytes}
test "$(sha256sum {shlex.quote(triton_kernels_archive)} | cut -d' ' -f1)" = {shlex.quote(config.triton_kernels_archive_sha256)}
tar -xzf {shlex.quote(triton_kernels_archive)} --strip-components=1 -C {shlex.quote(context + '/triton-kernels-source')}
test -f {shlex.quote(context + '/triton-kernels-source/LICENSE')}
test -f {shlex.quote(context + '/triton-kernels-source/python/triton_kernels/triton_kernels/__init__.py')}
printf 'url=%s\nbytes=%s\nsha256=%s\ncommit=%s\n' \
  {shlex.quote(config.triton_kernels_archive_url)} \
  {config.triton_kernels_archive_bytes} \
  {shlex.quote(config.triton_kernels_archive_sha256)} \
  {shlex.quote(config.triton_kernels_commit)} \
  > {shlex.quote(artifacts + '/triton-kernels-archive.txt')}

python3 - {shlex.quote(context + '/source')} {shlex.quote(artifacts + '/source-context.sha256')} <<'PY'
{context_generator}PY
python3 - {shlex.quote(context + '/triton-source')} {shlex.quote(artifacts + '/triton-context.sha256')} <<'PY'
{context_generator}PY
python3 - {shlex.quote(context + '/triton-llvm')} {shlex.quote(artifacts + '/triton-llvm-context.sha256')} <<'PY'
{context_generator}PY
python3 - {shlex.quote(context + '/triton-kernels-source')} {shlex.quote(artifacts + '/triton-kernels-context.sha256')} <<'PY'
{context_generator}PY
cat > {shlex.quote(context + '/Dockerfile')} <<'DOCKERFILE_EOF'
{dockerfile}DOCKERFILE_EOF
cp -- {shlex.quote(context + '/Dockerfile')} {shlex.quote(artifacts + '/Dockerfile')}
cp -- {shlex.quote(source + '/LICENSE')} {shlex.quote(artifacts + '/LICENSE')}
cp -- {shlex.quote(source + '/NOTICE')} {shlex.quote(artifacts + '/NOTICE')}
cp -- {shlex.quote(context + '/triton-source/LICENSE')} {shlex.quote(artifacts + '/TRITON-LICENSE')}
cp -- {shlex.quote(context + '/triton-llvm/include/llvm/Support/LICENSE.TXT')} {shlex.quote(artifacts + '/LLVM-LICENSE.TXT')}
cp -- {shlex.quote(context + '/triton-kernels-source/LICENSE')} {shlex.quote(artifacts + '/TRITON-KERNELS-LICENSE')}

install -d -m 0700 {shlex.quote(docker_exec)}
{dockerd} >{shlex.quote(run_root + '/dockerd.log')} 2>&1 &
launcher_pid=$!
for _ in $(seq 1 120); do
  [ -S {shlex.quote(docker_socket)} ] && {shell_join(docker_command(config, 'info'))} >/dev/null 2>&1 && break
  kill -0 "$launcher_pid" 2>/dev/null || fail 'isolated dockerd exited'
  sleep 1
done
[ -S {shlex.quote(docker_socket)} ] || fail 'isolated Docker socket did not appear'
base_image_id="$({inspect_id})"
test "$base_image_id" = {shlex.quote(config.base_image_id)} || fail 'cached base image ID drifted'

{shell_join(build_argv)}
output_identity="$({inspect_output})"
case "$output_identity" in sha256:*'|amd64|linux') ;; *) fail 'output image identity is invalid' ;; esac
printf '%s\n' "$output_identity" > {shlex.quote(artifacts + '/image-identity.txt')}
{inspect_json} > {shlex.quote(artifacts + '/image-inspect.json')}
{history} > {shlex.quote(artifacts + '/image-history.txt')}
{audit}
{save} | gzip -1 > {shlex.quote(artifacts + '/image.tar.gz')}

printf '%s\n' {shlex.quote(config.source_commit)} > {shlex.quote(artifacts + '/source-commit.txt')}
printf '%s\n' {shlex.quote(config.triton_commit)} > {shlex.quote(artifacts + '/triton-commit.txt')}
printf '%s\n' {shlex.quote(config.triton_kernels_commit)} > {shlex.quote(artifacts + '/triton-kernels-commit.txt')}
printf '%s\n' "$base_image_id" > {shlex.quote(artifacts + '/base-image-id.txt')}
(cd {shlex.quote(artifacts)} && find . -maxdepth 1 -type f ! -name artifact-files.sha256 ! -name .complete -printf '%f\\0' | LC_ALL=C sort -z | xargs -0 sha256sum > artifact-files.sha256)
printf 'complete\n' > {shlex.quote(artifacts + '/.complete')}
chmod -R go-rwx {shlex.quote(artifacts)}
mv -- {shlex.quote(artifacts)} {shlex.quote(build)}

(cd {shlex.quote(lock)} && sha256sum -c lock-files.sha256)
(cd {shlex.quote(lock)} && sha256sum -c wheelhouse.sha256)
(cd {shlex.quote(build)} && sha256sum -c artifact-files.sha256)
available_after="$(df -B1 --output=avail /data | tail -n 1 | tr -d ' ')"
test "$available_after" -ge {config.minimum_post_build_available_bytes} || fail 'post-build space is below gate'
printf 'output_image_identity=%s\n' "$output_identity"
printf 'post_build_available_bytes=%s\n' "$available_after"
printf 'offline_source_build=PASS\n'
'''


def cleanup_script(config: Config) -> str:
    """Converge the isolated daemon and remove only incomplete build data."""
    base_cleanup = runtime_tool.cleanup_script(config)
    build = shlex.quote(str(config.remote_build))
    build_temp = shlex.quote(str(config.remote_build_temp))
    return f'''{base_cleanup}
for _ in $(seq 1 30); do
  if ! pgrep -af '[d]ocker build.*z100l-source-build|[s]etup.py build_ext.*gfx906|[t]riton-gfx906-src' >/dev/null; then
    break
  fi
  sleep 1
done
if pgrep -af '[d]ocker build.*z100l-source-build|[s]etup.py build_ext.*gfx906|[t]riton-gfx906-src' >/dev/null; then
  printf 'STOP: source-build processes did not converge\\n' >&2
  exit 1
fi
for path in {build_temp}; do
  if [ -e "$path" ] || [ -L "$path" ]; then
    test -d "$path" && test ! -L "$path"
    test "$(readlink -f "$path")" = "$path"
    test "$(findmnt -rn -o TARGET | awk -v root="$path" '$0 == root || index($0, root "/") == 1' | wc -l)" -eq 0
    rm -rf --one-file-system -- "$path"
  fi
done
if [ -e {build} ] || [ -L {build} ]; then
  test -d {build} && test ! -L {build}
  test "$(readlink -f {build})" = {build}
  if [ ! -f {build}/.complete ]; then
    test "$(findmnt -rn -o TARGET | awk -v root={build} '$0 == root || index($0, root "/") == 1' | wc -l)" -eq 0
    rm -rf --one-file-system -- {build}
  fi
fi
printf 'source_build_cleanup=PASS\n'
'''


def post_audit_script(config: Config, expect_complete: bool) -> str:
    """Verify the persistent lock/build artifacts and ephemeral boundaries."""
    lock = shlex.quote(str(config.remote_lock))
    build = shlex.quote(str(config.remote_build))
    complete = (
        f'''test -d {build} && test ! -L {build}
test -f {build}/.complete
(cd {build} && sha256sum -c artifact-files.sha256)
test -s {build}/image.tar.gz
test -s {build}/sbom.spdx.json
test -s {build}/gfx906-files.txt'''
        if expect_complete
        else f'test ! -e {build} && test ! -L {build}'
    )
    return f'''set -o errexit -o nounset -o pipefail
test "$(pgrep -af '[d]ockerd.*z100l-source-build|[d]ocker build.*z100l-source-build|[s]etup.py build_ext.*gfx906|[t]riton-gfx906-src' | wc -l)" -eq 0
test ! -e {shlex.quote(str(config.remote_run_root))}
test ! -e {shlex.quote(str(config.remote_build_temp))}
test "$(findmnt -rn -o TARGET | awk -v root={shlex.quote(str(config.remote_root))} '$0 == root || index($0, root "/") == 1' | wc -l)" -eq 0
test -f {lock}/.complete
(cd {lock} && sha256sum -c lock-files.sha256)
(cd {lock} && sha256sum -c wheelhouse.sha256)
{complete}
test -d {shlex.quote(str(config.remote_cache))}
test ! -L {shlex.quote(str(config.remote_cache))}
test "$(stat -c '%a:%u' {shlex.quote(str(config.remote_cache))})" = '710:0'
printf 'source_build_state={'present' if expect_complete else 'absent'}\n'
printf 'source_build_post_audit=PASS\n'
'''
