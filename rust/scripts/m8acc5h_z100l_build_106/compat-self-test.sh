#!/usr/bin/env bash
set -o errexit -o nounset -o pipefail

umask 077

readonly SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
readonly REPO_ROOT="$(cd "$SCRIPT_DIR/../../.." && pwd -P)"
# shellcheck disable=SC1091
source "$REPO_ROOT/hack/lib/init.sh"

printf '[1/6] Python and shell syntax\n'
for script in "$SCRIPT_DIR"/compat_*.py; do
  python3 -m py_compile "$script"
done
for script in "$SCRIPT_DIR"/compat-*.sh; do
  bash -n "$script"
done

printf '[2/6] frozen image, wheel, and overlay identities\n'
python3 - "$SCRIPT_DIR" <<'PY'
import sys

sys.path.insert(0, sys.argv[1])
from compat_config import CompatConfig

config = CompatConfig()
assert config.accepted_base_image == 'gpustack/z100l-vllm:gfx906-ea1623ed'
assert config.accepted_base_image_id == (
    'sha256:4948dcf6a7682a64ef758b82b32a327bb39a70c03d8548c089736d580b03f892'
)
assert config.output_image.endswith('gfx906-ea1623ed-numpy1-segstride1')
assert config.attention_overlay_source_sha256 == (
    'a0ab1ecf6128b9091f6c1c7cf650758093bc6ed597bf6238d760f4a16bf5758a'
)
assert config.attention_overlay_sha256 == (
    '5b968f4cc3caf025a4d6b1656f9d6fe17fbb74357c7dd9c2c21ba71048c109a5'
)
assert config.attention_overlay_patched_sha256 == (
    '8e58fb53faecc16716c13d73f8982337304eb07fffecd113cec2ce438374dfe0'
)
assert config.requirements_common_sha256 == (
    'fc28cf66d8a34f6d96e3b9cbbf825057926b8ba8ec9371dd2cc2920c5e053710'
)
assert [(item['name'], item['version']) for item in config.wheels] == [
    ('numpy', '1.26.4'),
    ('opencv-python-headless', '4.11.0.86'),
]
assert config.wheels[0]['bytes'] == 18_240_889
assert config.wheels[0]['sha256'] == (
    'ffa75af20b44f8dba823498024771d5ac50620e6915abac414251bd971b4529f'
)
assert config.wheels[1]['bytes'] == 49_969_856
assert config.wheels[1]['sha256'] == (
    '0e0a27c19dd1f40ddff94976cfe43066fbbe9dfbb2ec1907d66c19caef42a57b'
)
assert config.authorization_stage == (
    'M8-ACC.5H-Z100L-numpy1-attention-segstride1-offline-build'
)
assert config.removed_distributions == {'cupy-cuda12x': '14.0.1'}
assert config.expected_resolved_pip_check_issues == [
    (
        'amd-quark 0.11.1 has requirement numpy<=2.1.3, '
        'but you have numpy 2.2.6.'
    ),
    (
        'cupy 12.3.0 has requirement numpy<1.29,>=1.20, '
        'but you have numpy 2.2.6.'
    ),
]
PY

printf '[3/6] exact dependency patch and offline Dockerfile\n'
python3 - "$SCRIPT_DIR" <<'PY'
import contextlib
import io
import sys
import tempfile
from pathlib import Path

sys.path.insert(0, sys.argv[1])
import compat_plan
from compat_config import CompatConfig

config = CompatConfig()
dockerfile = compat_plan.dockerfile(config)
patch = compat_plan.patch_script(config)
image_audit = compat_plan.image_audit_script()
pip_check_snapshot = compat_plan.pip_check_snapshot_script()
pip_check_compare = compat_plan.pip_check_compare_script(config)
plan = compat_plan.plan_value(config)
build = compat_plan.build_command(config)
assert dockerfile.startswith(f'FROM {config.accepted_base_image}\n')
assert '--no-index --no-deps' in dockerfile
assert '--force-reinstall' in dockerfile
assert 'python3 setup.py egg_info --egg-base .' in dockerfile
assert 'python3 -m pip uninstall --yes cupy-cuda12x' in dockerfile
assert "printf '%s\\n' 'cupy-cuda12x==14.0.1'" in dockerfile
assert "printf '%s\n' 'cupy-cuda12x==14.0.1'" not in dockerfile
assert 'pip-check-base.txt' in dockerfile
assert 'pip-check-candidate.txt' in dockerfile
assert 'python3 /tmp/pip-check-compare.py' in dockerfile
assert '/opt/gpustack-numpy-compat-audit/pip-check-compare.py' in dockerfile
assert 'python3 /tmp/image-audit.py' in dockerfile
assert 'COPY attention-overlay-target.py /tmp/attention-overlay-target.py' in dockerfile
assert config.attention_overlay_source_sha256 in dockerfile
assert config.attention_overlay_patched_sha256 in dockerfile
assert config.attention_overlay_sha256 in dockerfile
assert dockerfile.index('COPY attention-overlay-target.py') < dockerfile.index(
    'python3 /tmp/patch-runtime-requirements.py'
)
assert dockerfile.index(
    'install -m 0644 /tmp/attention-overlay-target.py'
) > dockerfile.index('python3 /tmp/image-audit.py')
assert "numpy.__version__ != '1.26.4'" in image_audit
assert "cv2.__version__ != '4.11.0'" in image_audit
assert 'torch.from_numpy(array)' in image_audit
assert "[sys.executable, '-m', 'pip', 'check']" in pip_check_snapshot
assert 'difflib.unified_diff' in pip_check_compare
assert 'vllm --help >/dev/null' in dockerfile
assert '--device' not in dockerfile
assert '/dev/kfd' not in dockerfile
assert '/dev/dri' not in dockerfile
assert plan['device_mappings'] == []
assert plan['recompile_gfx906_extensions'] is False
assert plan['source_overlays'] == [
    {
        'target': str(config.attention_overlay_target),
        'source_sha256': config.attention_overlay_source_sha256,
        'patch_sha256': config.attention_overlay_sha256,
        'patched_sha256': config.attention_overlay_patched_sha256,
        'application': 'post-numpy1-python-source-replacement',
    }
]
assert '--network=none' in build

with tempfile.TemporaryDirectory() as directory:
    target = Path(directory) / 'common.txt'
    lines = [f'package-{index}' for index in range(36)]
    lines[4] = 'numpy'
    lines[35] = 'opencv-python-headless >= 4.13.0    # required for video IO'
    target.write_text('\n'.join(lines) + '\n', encoding='utf-8')
    executable = patch.replace(
        "Path('/opt/gpustack-z100-vllm/requirements/common.txt')",
        f'Path({str(target)!r})',
    )
    exec(compile(executable, '<dependency-patch>', 'exec'), {})
    changed = target.read_text(encoding='utf-8').splitlines()
    assert changed[4] == config.numpy_requirement
    assert changed[35] == config.opencv_requirement
    try:
        exec(compile(executable, '<dependency-patch-repeat>', 'exec'), {})
    except SystemExit:
        pass
    else:
        raise AssertionError('dependency patch accepted an already changed input')

with tempfile.TemporaryDirectory() as directory:
    output = Path(directory) / 'pip-check.txt'
    status = Path(directory) / 'pip-check.exit'
    command = [
        sys.executable,
        '-c',
        "import sys; print('z issue'); print('a issue'); "
        "print('z issue'); sys.exit(1)",
    ]
    executable = pip_check_snapshot.replace(
        "[sys.executable, '-m', 'pip', 'check']",
        repr(command),
    )
    original_argv = sys.argv
    try:
        sys.argv = ['pip-check-snapshot', str(output), str(status)]
        exec(compile(executable, '<pip-check-snapshot>', 'exec'), {})
    finally:
        sys.argv = original_argv
    assert output.read_text(encoding='utf-8') == 'a issue\nz issue\n'
    assert status.read_text(encoding='utf-8') == '1\n'

with tempfile.TemporaryDirectory() as directory:
    base = Path(directory) / 'base.txt'
    candidate = Path(directory) / 'candidate.txt'
    base.write_text(
        '\n'.join([*config.expected_resolved_pip_check_issues, 'stable issue'])
        + '\n',
        encoding='utf-8',
    )
    candidate.write_text('stable issue\n', encoding='utf-8')
    original_argv = sys.argv
    output = io.StringIO()
    try:
        sys.argv = ['pip-check-compare', str(base), str(candidate)]
        with contextlib.redirect_stdout(output):
            exec(compile(pip_check_compare, '<pip-check-compare>', 'exec'), {})
    finally:
        sys.argv = original_argv
    accepted = output.getvalue()
    assert accepted.count('resolved_pip_check_issue=') == 2

with tempfile.TemporaryDirectory() as directory:
    base = Path(directory) / 'base.txt'
    candidate = Path(directory) / 'candidate.txt'
    base.write_text(
        '\n'.join([*config.expected_resolved_pip_check_issues, 'stable issue'])
        + '\n',
        encoding='utf-8',
    )
    candidate.write_text('new issue\nstable issue\n', encoding='utf-8')
    original_argv = sys.argv
    output = io.StringIO()
    try:
        sys.argv = ['pip-check-compare', str(base), str(candidate)]
        try:
            with contextlib.redirect_stdout(output):
                exec(compile(pip_check_compare, '<pip-check-compare>', 'exec'), {})
        except SystemExit as error:
            assert 'differs from the frozen resolution' in str(error)
        else:
            raise AssertionError('dependency comparator accepted an added issue')
    finally:
        sys.argv = original_argv
    difference = output.getvalue()
    assert '--- pip-check-base.txt' in difference
    assert '+++ pip-check-candidate.txt' in difference
    assert '+new issue' in difference

with tempfile.TemporaryDirectory() as directory:
    base = Path(directory) / 'base.txt'
    candidate = Path(directory) / 'candidate.txt'
    base.write_text('stable issue\n', encoding='utf-8')
    candidate.write_text('stable issue\n', encoding='utf-8')
    original_argv = sys.argv
    output = io.StringIO()
    try:
        sys.argv = ['pip-check-compare', str(base), str(candidate)]
        try:
            with contextlib.redirect_stdout(output):
                exec(compile(pip_check_compare, '<pip-check-compare>', 'exec'), {})
        except SystemExit:
            pass
        else:
            raise AssertionError('dependency comparator accepted missing base issues')
    finally:
        sys.argv = original_argv
    assert 'missing expected base issues:' in output.getvalue()
PY

printf '[4/6] attention overlay and address contracts\n'
python3 - "$SCRIPT_DIR" <<'PY'
import sys

sys.path.insert(0, sys.argv[1])
import attention_stride_overlay
from compat_config import CompatConfig

config = CompatConfig()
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
active_segments = 16
segment_capacity = 256
padded_head_size = 64
for token in (0, 1, 2):
    for head in (0, 1, 13):
        for segment in (0, 15):
            offset = attention_stride_overlay.scalar_offset(
                token, head, segment, heads, segment_capacity
            )
            assert offset == (
                token * heads * segment_capacity
                + head * segment_capacity
                + segment
            )
            output = attention_stride_overlay.output_offset(
                token,
                head,
                segment,
                63,
                heads,
                segment_capacity,
                padded_head_size,
            )
            assert output == offset * padded_head_size + 63
            legacy = attention_stride_overlay.scalar_offset(
                token, head, segment, heads, active_segments
            )
            if token or head:
                assert legacy != offset

row_zero = attention_stride_overlay.scalar_offset(
    0, 1, 3, heads, segment_capacity
)
row_one = attention_stride_overlay.scalar_offset(
    1, 1, 3, heads, segment_capacity
)
assert row_one - row_zero == heads * segment_capacity
PY

printf '[5/6] generated remote program contracts\n'
python3 - "$SCRIPT_DIR" <<'PY'
import subprocess
import sys

sys.path.insert(0, sys.argv[1])
import compat_preflight
import compat_runtime_tool
from compat_config import CompatConfig

config = CompatConfig()
programs = {
    'preflight': compat_preflight.remote_script(config),
    'build': compat_runtime_tool.build_script(config),
    'cleanup-keep': compat_runtime_tool.cleanup_script(config, True),
    'cleanup-remove': compat_runtime_tool.cleanup_script(config, False),
    'post-success': compat_runtime_tool.post_audit_script(config, True),
    'post-failure': compat_runtime_tool.post_audit_script(config, False),
}
for name, script in programs.items():
    result = subprocess.run(
        ['bash', '-n'],
        input=script,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
        check=False,
    )
    assert result.returncode == 0, f'{name}: {result.stderr}'

build = programs['build']
assert '--network=none' in build
assert '--network=host' not in build
assert '--device' not in build
assert '/dev/kfd' not in build
assert '/dev/dri' not in build
assert config.accepted_base_image_id in build
assert config.wheels[0]['sha256'] in build
assert config.wheels[1]['sha256'] in build
assert 'compatibility_audit=PASS' in build
assert config.attention_overlay_source_sha256 in build
assert config.attention_overlay_sha256 in build
assert config.attention_overlay_patched_sha256 in build
assert 'patch --batch --fuzz=0 --dry-run' in build
assert 'attention-overlay-identity.txt' in build
assert 'attention-overlay-target.py' in build
assert 'attention-overlay-target.sha256' in build
assert 'vllm-attention-segment-stride.patch' in build
assert 'sbom.spdx.json' in build
assert 'python-packages.json' in build
assert 'pip-check-base.txt' in build
assert 'pip-check-candidate.txt' in build
assert '/artifacts/pip-check-compare.py' in build
assert 'cmp /opt/gpustack-numpy-compat-audit' not in build
assert 'removed-distributions.txt' in build
assert 'runtime-versions.json' in build
assert 'image.tar.gz' not in build
assert 'rm -rf --one-file-system' in programs['cleanup-remove']
assert config.output_image in programs['cleanup-remove']
assert 'image rm' in programs['cleanup-remove']
assert 'image rm' not in programs['cleanup-keep']
assert 'pip-check-compare.py' in programs['post-success']
assert 'cmp ' not in programs['post-success']
assert str(config.remote_docker_data) not in programs['cleanup-remove'].split(
    'rm -rf --one-file-system'
)[-1]
assert 'accelerator_gate=not-required-build-has-zero-device-mappings' in programs[
    'preflight'
]
assert 'patch python3' in programs['preflight']
for index, digest in enumerate(config.accepted_source_artifact_hashes.values()):
    command = f"printf 'accepted_artifact_hash_{index}={digest}\\n'"
    position = programs['preflight'].index(command) + len(command)
    assert programs['preflight'][position] == '\n'
PY

printf '[6/6] authorization and evidence binding\n'
python3 - "$SCRIPT_DIR" <<'PY'
import json
import os
import sys
import tempfile
from pathlib import Path

sys.path.insert(0, sys.argv[1])
import support
from compat_config import CompatConfig

config = CompatConfig()
if os.name == 'nt':
    support.private_file = lambda path: None
with tempfile.TemporaryDirectory() as directory:
    path = Path(directory) / 'authorization.json'
    path.write_text(
        json.dumps(
            {
                'stage': config.authorization_stage,
                'approved': True,
                'expected_head': '1' * 40,
                'preflight_manifest_sha256': '2' * 64,
                'nonce': 'compat-self-test',
            }
        ),
        encoding='utf-8',
    )
    path.chmod(0o600)
    support.validate_authorization(
        path,
        '1' * 40,
        '2' * 64,
        config.authorization_stage,
    )
snapshot_a = '''[containers]
{"ID":"container-a","RunningFor":"4 weeks ago","Status":"Exited (0) 4 weeks ago"}
[images]
{"ID":"sha256:image-a","CreatedSince":"4 weeks ago","Repository":"example.invalid/runner"}
'''
snapshot_b = '''[containers]
{"ID":"container-a","RunningFor":"5 weeks ago","Status":"Exited (0) 5 weeks ago"}
[images]
{"ID":"sha256:image-a","CreatedSince":"5 weeks ago","Repository":"example.invalid/runner"}
'''
assert support.canonicalize_docker_snapshot(
    snapshot_a
) == support.canonicalize_docker_snapshot(snapshot_b)
orchestrator = Path(f'{sys.argv[1]}/compat_build.py').read_text(encoding='utf-8')
assert 'authorization.unlink()' in orchestrator
assert 'main Docker identity drifted' in orchestrator
assert 'compat_runtime_tool.cleanup_script' in orchestrator
assert 'compat_runtime_tool.post_audit_script' in orchestrator
PY

printf 'z100l_numpy_compat_self_test=PASS\n'
