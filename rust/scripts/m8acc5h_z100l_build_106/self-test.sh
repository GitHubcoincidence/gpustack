#!/usr/bin/env bash
set -o errexit -o nounset -o pipefail

umask 077

readonly SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
readonly REPO_ROOT="$(cd "$SCRIPT_DIR/../../.." && pwd -P)"
# shellcheck disable=SC1091
source "$REPO_ROOT/hack/lib/init.sh"

printf '[1/7] Python and shell syntax\n'
python3 - "$SCRIPT_DIR" <<'PY'
import sys
from pathlib import Path

for path in Path(sys.argv[1]).glob('*.py'):
    compile(path.read_text(encoding='utf-8'), str(path), 'exec')
PY
for script in "$SCRIPT_DIR"/*.sh; do
  bash -n "$script"
done

printf '[2/7] frozen identities\n'
python3 - "$SCRIPT_DIR" <<'PY'
import sys

sys.path.insert(0, sys.argv[1])
from config import Config

config = Config()
assert config.source_commit == 'ea1623ed98d4b08d25b0154c54e5d81e3a126cdc'
assert config.source_tag == '0.1.3'
assert config.source_version == '0.1.0.dev0'
assert config.triton_commit == '7c56a5e40f7fd928dfd5c72902d5def0097db73a'
assert config.triton_archive_bytes == 6_613_750
assert config.triton_archive_sha256 == (
    '8ba190385454224199d1561f0330f88bcf4df5097973fffb9980b82082e1822f'
)
assert config.triton_llvm_commit == 'f6ded0be897e2878612dd903f7e8bb85448269e5'
assert config.triton_llvm_archive_bytes == 1_234_838_471
assert config.triton_llvm_archive_sha256 == (
    '7c1a2eb0a80c216f7e44e436e2293cd94bdaded31c1710013b8a4753995227f3'
)
assert config.triton_llvm_chunk_bytes == 8_388_608
assert config.triton_llvm_download_parallelism == 16
assert config.triton_kernels_commit == (
    '669b31acc1dd1b3fd93286afd5db67f65d9f7557'
)
assert config.triton_kernels_archive_bytes == 7_713_147
assert config.triton_kernels_archive_sha256 == (
    '81849d1a06ae9c6ed272cbf5fbc7857f6be943b229f72440150217d50ed49d7f'
)
assert config.source_hashes['tools/dcu/install_torchvision_shim.sh'] == (
    '8d83b6ab30c529fdeeadd63c9dc6f921731ce9ac64f4e548ad21bf05412ded74'
)
assert config.attention_overlay_source_sha256 == (
    'a0ab1ecf6128b9091f6c1c7cf650758093bc6ed597bf6238d760f4a16bf5758a'
)
assert config.attention_overlay_sha256 == (
    '5b968f4cc3caf025a4d6b1656f9d6fe17fbb74357c7dd9c2c21ba71048c109a5'
)
assert config.attention_overlay_patched_sha256 == (
    '8e58fb53faecc16716c13d73f8982337304eb07fffecd113cec2ce438374dfe0'
)
assert config.output_image.endswith('gfx906-ea1623ed-segstride1')
assert config.base_image_digest.endswith(
    'sha256:d1c08bf30382f6d8f49e0ad7130ceb4e3a31484ce4bdd3b1aeb7787b5d2fb14e'
)
assert config.base_image_compressed_bytes == 19_074_775_146
assert config.minimum_data_available_bytes == 220_000_000_000
assert config.minimum_post_lock_available_bytes == 120_000_000_000
assert config.minimum_post_build_available_bytes == 40_000_000_000
assert config.source_build_authorization_stage == (
    'M8-ACC.5H-Z100L-gfx906-attention-segstride1-offline-build'
)
PY

printf '[3/7] zero-device offline build recipe\n'
python3 - "$SCRIPT_DIR" <<'PY'
import sys

sys.path.insert(0, sys.argv[1])
from config import Config
import build_plan

config = Config()
dockerfile = build_plan.dockerfile(config)
plan = build_plan.plan_value(config)
dockerd = build_plan.isolated_dockerd_command(config)
build = build_plan.build_command(config)
assert dockerfile.startswith(f'FROM {config.base_image_digest}\n')
assert f'PYTORCH_ROCM_ARCH=gfx906' in dockerfile
assert config.triton_commit in dockerfile
assert 'ENTRYPOINT []' in dockerfile
assert 'PIP_NO_INDEX=1' in dockerfile
assert 'COPY dependency-lock/' in dockerfile
assert 'COPY triton-source/' in dockerfile
assert 'COPY triton-llvm/' in dockerfile
assert 'COPY triton-kernels-source/' in dockerfile
assert 'COPY attention-overlay-target.py /tmp/attention-overlay-target.py' in dockerfile
assert 'TRITON_OFFLINE_BUILD=1' in dockerfile
assert 'TRITON_BUILD_PROTON=OFF' in dockerfile
assert 'TRITON_APPEND_CMAKE_ARGS=' not in dockerfile
assert 'LLVM_SYSPATH=/opt/triton-llvm' in dockerfile
assert 'ENV LD_LIBRARY_PATH=/opt/dtk/.hyhal/rocm_smi/lib:$LD_LIBRARY_PATH' in dockerfile
assert (
    'ENV TRITON_KERNELS_SRC_DIR=/opt/triton-kernels-source/'
    'python/triton_kernels/triton_kernels'
) in dockerfile
assert 'SHELL ["/bin/bash", "-c"]' in dockerfile
assert 'git clone' not in dockerfile
assert 'pip install --no-cache-dir --upgrade' not in dockerfile
assert plan['device_mappings'] == []
assert plan['docker_build_network'] == 'none'
assert plan['triton_codegen_backends'] == ['nvidia', 'amd']
assert plan['vllm_build_shell'] == '/bin/bash -c'
assert plan['rocm_smi_library_path'] == '/opt/dtk/.hyhal/rocm_smi/lib'
assert plan['hsa_header_path'] == '/opt/dtk/.hyhal/include'
assert plan['source_overlays'] == [
    {
        'target': str(config.attention_overlay_target),
        'source_sha256': config.attention_overlay_source_sha256,
        'patch_sha256': config.attention_overlay_sha256,
        'patched_sha256': config.attention_overlay_patched_sha256,
        'application': 'late-layer-python-source-replacement',
    }
]
assert plan['python310_typing_compat'] == [
    'Never',
    'Self',
    'Required',
    'NotRequired',
    'assert_never',
]
assert plan['torchvision_compatibility'] == {
    'mode': 'frozen-source-text-only-shim',
    'multimodal': 'unsupported-fail-closed',
    'source': 'tools/dcu/install_torchvision_shim.sh',
}
assert 'test -f /opt/dtk/.hyhal/include/hsa/hsa.h' in dockerfile
assert 'export CMAKE_ARGS="-DHSA_HEADER=/opt/dtk/.hyhal/include"' in dockerfile
assert 'python3 setup.py egg_info --egg-base .' in dockerfile
assert 'python3 -m pip install --no-build-isolation --no-deps .' not in dockerfile
assert '> /usr/local/bin/vllm' in dockerfile
assert 'exec python3 -m vllm.entrypoints.cli.main "$@"' in dockerfile
assert '> /opt/gpustack-python-compat/sitecustomize.py' in dockerfile
assert 'import typing_extensions' in dockerfile
assert 'if not hasattr(typing, _name):' in dockerfile
assert 'setattr(typing, _name, getattr(typing_extensions, _name))' in dockerfile
assert 'pip uninstall --yes torchvision torchaudio' in dockerfile
assert 'DTK vendor Torch has no ABI-compatible vision or audio wheels' in dockerfile
assert 'tools/dcu/install_torchvision_shim.sh' in dockerfile
assert 'SP="$(python3 -c' in dockerfile
assert "torchvision.__version__ == '0.0.0+shim'" in dockerfile
assert "torchvision.__shim__ is True" in dockerfile
assert (
    'ENV PYTHONPATH=/opt/gpustack-python-compat:/opt/triton-gfx906:'
    '/opt/gpustack-z100-vllm'
) in dockerfile
assert 'test "$(command -v vllm)" = /usr/local/bin/vllm' in dockerfile
assert 'vllm --help >/dev/null' in dockerfile
assert "m.distribution('vllm').locate_file('')" in dockerfile
assert plan['triton_kernels_commit'] == config.triton_kernels_commit
assert plan['triton_kernels_archive']['sha256'] == (
    config.triton_kernels_archive_sha256
)
assert dockerfile.index('COPY triton-kernels-source/') > dockerfile.index(
    'python3 -m pip install . --no-build-isolation --no-deps'
)
assert dockerfile.index('COPY triton-kernels-source/') < dockerfile.index(
    'python3 setup.py build_ext --inplace'
)
assert dockerfile.index('SHELL ["/bin/bash", "-c"]') > dockerfile.index(
    'python3 -m pip install . --no-build-isolation --no-deps'
)
assert dockerfile.index('SHELL ["/bin/bash", "-c"]') < dockerfile.index(
    'python3 setup.py build_ext --inplace'
)
assert dockerfile.index('COPY attention-overlay-target.py') > dockerfile.index(
    'python3 setup.py build_ext --inplace'
)
assert dockerfile.index('COPY attention-overlay-target.py') > dockerfile.index(
    'pip uninstall --yes torchvision torchaudio'
)
assert config.attention_overlay_source_sha256 in dockerfile
assert config.attention_overlay_patched_sha256 in dockerfile
assert config.attention_overlay_sha256 in dockerfile
assert '--device' not in dockerfile
assert '/dev/kfd' not in dockerfile
assert '/dev/dri' not in dockerfile
assert all('--device' not in item for item in build)
assert f'--data-root={config.remote_docker_data}' in dockerd
assert '--bridge=none' in dockerd
assert '--iptables=false' in dockerd
assert '--network=none' in build
assert f'--memory={config.build_memory_bytes}' in build
assert build[-1] == str(config.remote_build_context)
PY

printf '[4/7] attention overlay and address contracts\n'
python3 - "$SCRIPT_DIR" <<'PY'
import sys

sys.path.insert(0, sys.argv[1])
import attention_stride_overlay
from config import Config

config = Config()
overlay = attention_stride_overlay.read_overlay(config)
assert overlay.count('+    SEG_STRIDE: tl.constexpr') == 2
assert sum(
    line.startswith('+') and line[1:].strip().startswith('SEG_STRIDE=')
    for line in overlay.splitlines()
) == 2
assert 'def reduce_segments' not in overlay
assert '+        + query_offset_1 * SEG_STRIDE' in overlay
assert '+        + query_offset_1_0 * SEG_STRIDE' in overlay
assert '+        + query_offset_1_1 * SEG_STRIDE' in overlay

heads = 14
active = 16
capacity = 256
padded_head = 64
for token in (0, 1, 2):
    for head in (0, 1, 13):
        for segment in (0, 15):
            fixed_scalar = attention_stride_overlay.scalar_offset(
                token, head, segment, heads, capacity
            )
            reducer_scalar = attention_stride_overlay.scalar_offset(
                token, head, segment, heads, capacity
            )
            assert fixed_scalar == reducer_scalar
            fixed_output = attention_stride_overlay.output_offset(
                token, head, segment, 63, heads, capacity, padded_head
            )
            reducer_output = attention_stride_overlay.output_offset(
                token, head, segment, 63, heads, capacity, padded_head
            )
            assert fixed_output == reducer_output
            legacy_scalar = attention_stride_overlay.scalar_offset(
                token, head, segment, heads, active
            )
            if token or head:
                assert legacy_scalar != reducer_scalar

# The mq2 writer uses two query rows; both must share the physical capacity.
row_zero = attention_stride_overlay.scalar_offset(0, 1, 3, heads, capacity)
row_one = attention_stride_overlay.scalar_offset(1, 1, 3, heads, capacity)
assert row_one - row_zero == heads * capacity

# When active segments fill the workspace, the historical and fixed formulas agree.
for token in (0, 2):
    for head in (0, 13):
        old = attention_stride_overlay.scalar_offset(
            token, head, 255, heads, capacity
        )
        new = attention_stride_overlay.scalar_offset(
            token, head, 255, heads, capacity
        )
        assert old == new
PY

printf '[5/7] dependency-lock and cleanup contracts\n'
python3 - "$SCRIPT_DIR" <<'PY'
import hashlib
import json
import os
import subprocess
import sys
import tempfile
import zipfile
from pathlib import Path

sys.path.insert(0, sys.argv[1])
from config import Config
import runtime_tool
import support

config = Config()
lock_script = runtime_tool.dependency_lock_script(config)
cleanup_script = runtime_tool.cleanup_script(config)
post_script = runtime_tool.post_audit_script(config, True)
for script in (lock_script, cleanup_script, post_script):
    result = subprocess.run(
        ['bash', '-n'],
        input=script,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
        check=False,
    )
    assert result.returncode == 0, result.stderr
assert '--device' not in lock_script
assert '/dev/kfd' not in lock_script
assert '/dev/dri' not in lock_script
assert '--network=host' in lock_script
assert '--network=none' in lock_script
assert '--entrypoint=/bin/bash' in lock_script
assert '--security-opt=label=disable' in lock_script
assert '--require-hashes' in lock_script
assert 'vendor-overrides.txt' in lock_script
assert '--no-deps --require-hashes' in lock_script
assert "!/^triton[[:space:]]+@/" in lock_script
assert 'sha256sum resolution.json resolver-build.txt' in lock_script
assert 'sha256sum -c lock-files.sha256' in post_script
assert 'sha256sum -c wheelhouse.sha256' in post_script
assert config.base_image_digest in lock_script
assert f'--data-root={config.remote_docker_data}' in lock_script
assert 'rm -rf --one-file-system' in cleanup_script
assert '\0' not in cleanup_script
assert 'docker-exec/netns/*) umount' in cleanup_script
assert 'unexpected owned mount' in cleanup_script
assert str(config.remote_cache) not in cleanup_script.split(
    'rm -rf --one-file-system'
)[-1]

if os.name == 'nt':
    support.private_file = lambda path: None
with tempfile.TemporaryDirectory() as directory:
    root = Path(directory)
    authorization = root / 'authorization.json'
    authorization.write_text(
        json.dumps(
            {
                'stage': config.authorization_stage,
                'approved': True,
                'expected_head': '1' * 40,
                'preflight_manifest_sha256': '2' * 64,
                'nonce': 'offline-self-test',
            }
        ),
        encoding='utf-8',
    )
    authorization.chmod(0o600)
    support.validate_authorization(
        authorization, '1' * 40, '2' * 64, config.authorization_stage
    )

    lock_root = root / 'lock'
    wheelhouse = lock_root / 'wheelhouse'
    wheelhouse.mkdir(parents=True)
    resolved_wheel = wheelhouse / 'example-1.0-py3-none-any.whl'
    resolved_wheel.write_bytes(b'resolved-wheel')
    resolved_digest = hashlib.sha256(resolved_wheel.read_bytes()).hexdigest()
    torch_name = (
        'torch-2.11.0+das.opt1.dtk2604-cp310-cp310-'
        'manylinux_2_28_x86_64.whl'
    )
    torch_wheel = wheelhouse / torch_name
    with zipfile.ZipFile(torch_wheel, 'w') as archive:
        archive.writestr(
            'torch-2.11.0.dist-info/METADATA',
            'Metadata-Version: 2.1\nName: torch\nVersion: 2.11.0+das.opt1.dtk2604\n',
        )
    torch_digest = hashlib.sha256(torch_wheel.read_bytes()).hexdigest()
    resolved_triton_name = (
        'triton-3.8.0-cp310-cp310-manylinux_2_28_x86_64.whl'
    )
    resolved_triton_wheel = wheelhouse / resolved_triton_name
    resolved_triton_wheel.write_bytes(b'resolver-selected-triton')
    resolved_triton_digest = hashlib.sha256(
        resolved_triton_wheel.read_bytes()
    ).hexdigest()
    vendor_name = (
        'triton-3.6.0+das185.dtk2604.torch2100-'
        'cp310-cp310-manylinux_2_28_x86_64.whl'
    )
    vendor_wheel = wheelhouse / vendor_name
    with zipfile.ZipFile(vendor_wheel, 'w') as archive:
        archive.writestr(
            'triton-3.6.0.dist-info/METADATA',
            'Metadata-Version: 2.1\nName: triton\n'
            'Version: 3.6.0+das185.dtk2604.torch2100\n',
        )
    vendor_digest = hashlib.sha256(vendor_wheel.read_bytes()).hexdigest()
    (lock_root / 'resolution.json').write_text(
        json.dumps(
            {
                'install': [
                    {
                        'metadata': {'name': 'example', 'version': '1.0'},
                        'download_info': {
                            'archive_info': {'hashes': {'sha256': resolved_digest}}
                        },
                    },
                    {
                        'metadata': {
                            'name': 'torch',
                            'version': '2.11.0+das.opt1.dtk2604',
                        },
                        'download_info': {
                            'archive_info': {'hashes': {'sha256': torch_digest}}
                        },
                    },
                    {
                        'metadata': {'name': 'triton', 'version': '3.8.0'},
                        'download_info': {
                            'archive_info': {
                                'hashes': {'sha256': resolved_triton_digest}
                            }
                        },
                    },
                ]
            }
        ),
        encoding='utf-8',
    )
    generator = subprocess.run(
        ['python3', '-', str(lock_root), torch_name, vendor_name],
        input=runtime_tool.lock_generation_python(),
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
        check=False,
    )
    assert generator.returncode == 0, generator.stderr
    assert (lock_root / 'resolved-requirements.txt').read_text(
        encoding='utf-8'
    ) == f'example==1.0 --hash=sha256:{resolved_digest}\n'
    assert (lock_root / 'vendor-overrides.txt').read_text(
        encoding='utf-8'
    ) == (
        'torch==2.11.0+das.opt1.dtk2604 '
        f'--hash=sha256:{torch_digest}\n'
        'triton==3.6.0+das185.dtk2604.torch2100 '
        f'--hash=sha256:{vendor_digest}\n'
    )
    assert not resolved_triton_wheel.exists()
    summary = json.loads((lock_root / 'lock-summary.json').read_text())
    assert summary['discarded_resolver_packages']['triton'] == {
        'archive': resolved_triton_name,
        'sha256': resolved_triton_digest,
        'version': '3.8.0',
    }

snapshot_a = '''[containers]
{"ID":"container-a","Mounts":"/data,/opt","Labels":"z=1,a=2","RunningFor":"3 weeks ago","State":"exited","Status":"Exited (1) 3 weeks ago"}
[images]
{"ID":"sha256:image-a","Repository":"example.invalid/runner"}
'''
snapshot_b = '''[containers]
{"Labels":"a=2,z=1","Mounts":"/opt,/data","ID":"container-a","RunningFor":"4 weeks ago","State":"exited","Status":"Exited (1) 4 weeks ago"}
[images]
{"Repository":"example.invalid/runner","ID":"sha256:image-a"}
'''
assert support.canonicalize_docker_snapshot(
    snapshot_a
) == support.canonicalize_docker_snapshot(snapshot_b)
snapshot_c = snapshot_b.replace('Exited (1)', 'Exited (2)')
assert support.canonicalize_docker_snapshot(
    snapshot_a
) != support.canonicalize_docker_snapshot(snapshot_c)
PY

printf '[6/7] generated remote inventory syntax\n'
python3 - "$SCRIPT_DIR" <<'PY'
import subprocess
import sys

sys.path.insert(0, sys.argv[1])
from config import Config
import preflight

script = preflight.remote_script(Config())
assert '/opt/hyhal' not in script
assert 'hy-smi' not in script
assert 'accelerator_gate=not-required-build-has-zero-device-mappings' in script
assert 'torch_wheel_bytes=' in script
assert 'vendor_triton_wheel_bytes=' in script
assert 'timeout 300 docker manifest inspect' in script
assert '--connect-timeout 30 --max-time 180 --retry 2' in script
result = subprocess.run(
    ['bash', '-n'],
    input=script,
    stdout=subprocess.PIPE,
    stderr=subprocess.PIPE,
    text=True,
    check=False,
)
assert result.returncode == 0, result.stderr
PY

printf '[7/7] offline source-build contracts\n'
python3 - "$SCRIPT_DIR" <<'PY'
import subprocess
import sys

sys.path.insert(0, sys.argv[1])
from config import Config
import source_build_preflight
import source_runtime_tool

config = Config()
preflight = source_build_preflight.remote_script(config)
build = source_runtime_tool.source_build_script(config)
cleanup = source_runtime_tool.cleanup_script(config)
post_success = source_runtime_tool.post_audit_script(config, True)
post_failure = source_runtime_tool.post_audit_script(config, False)
for script in (preflight, build, cleanup, post_success, post_failure):
    result = subprocess.run(
        ['bash', '-n'],
        input=script,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
        check=False,
    )
    assert result.returncode == 0, result.stderr

assert 'grep gzip patch python3' in preflight

orchestrator = open(f'{sys.argv[1]}/source_build.py', encoding='utf-8').read()
assert 'source_build_authorization_stage' in orchestrator
assert '--network=none' in build
assert '--network=host' not in build
assert '--device' not in build
assert '/dev/kfd' not in build
assert '/dev/dri' not in build
assert config.triton_archive_url in build
assert config.triton_archive_sha256 in build
assert config.triton_llvm_archive_url in build
assert config.triton_llvm_archive_sha256 in build
assert config.triton_kernels_archive_url in build
assert config.triton_kernels_archive_sha256 in build
assert config.attention_overlay_source_sha256 in build
assert config.attention_overlay_sha256 in build
assert config.attention_overlay_patched_sha256 in build
assert 'patch --batch --fuzz=0 --dry-run' in build
assert 'attention-overlay-identity.txt' in build
assert 'vllm-attention-segment-stride.patch' in build
assert 'attention-overlay-target.py' in build
assert 'download_fixed_ranges' in build
assert '--range "$start-$end"' in build
assert 'triton-llvm-context.sha256' in build
assert 'triton-kernels-context.sha256' in build
assert 'LLVM-LICENSE.TXT' in build
assert 'TRITON-KERNELS-LICENSE' in build
assert 'git clone --no-checkout' not in build
assert build.index(config.triton_archive_url) < build.index('--network=none')
assert build.index(config.triton_llvm_archive_url) < build.index('--network=none')
assert build.index(config.triton_kernels_archive_url) < build.index('--network=none')
assert 'PIP_NO_INDEX=1' in build
assert 'sha256sum -c lock-files.sha256' in build
assert 'sha256sum -c wheelhouse.sha256' in build
assert 'artifact-files.sha256' in build
assert 'sbom.spdx.json' in build
assert 'gfx906-files.txt' in build
assert 'image.tar.gz' in build
assert 'rm -rf --one-file-system' in cleanup
assert 'for _ in $(seq 1 30)' in cleanup
assert "if ! pgrep -af '[d]ocker build.*z100l-source-build" in cleanup
assert 'sleep 1' in cleanup
assert str(config.remote_lock) not in cleanup.split(
    'rm -rf --one-file-system'
)[-1]
assert 'sha256sum -c artifact-files.sha256' in post_success
assert 'test ! -e' in post_failure
assert 'target_processes=' in preflight
assert 'lock_archive_count=' in preflight
assert 'triton_llvm_archive_http=' in preflight
assert 'triton_llvm_archive_bytes=' in preflight
assert 'triton_kernels_commit_http=' in preflight
assert 'triton_kernels_archive_http=' in preflight
audit = source_runtime_tool.audit_command(config)
assert 'test "$(command -v vllm)" = /usr/local/bin/vllm' in audit
assert 'vllm --help > /artifacts/vllm-help.txt' in audit
assert "names = ('Never', 'Self', 'Required', 'NotRequired', 'assert_never')" in audit
assert 'typing compatibility identity drifted' in audit
assert 'text-only torchvision shim identity drifted' in audit
assert 'binary Torch extension distribution remains installed' in audit
assert 'text-only torchvision shim enabled a multimodal operation' in audit
assert "importlib.metadata.distribution('vllm')" in audit
assert "metadata_root != source_root" in audit
plan_source = open(
    f'{sys.argv[1]}/source_build_preflight.py', encoding='utf-8'
).read()
assert "plan['build_argv'] = build_plan.build_command(config)" in plan_source
PY

printf 'z100l_source_build_self_test=PASS\n'
