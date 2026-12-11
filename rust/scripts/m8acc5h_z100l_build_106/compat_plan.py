#!/usr/bin/env python3
"""Render the frozen zero-device Z100L compatibility-layer plan."""

import argparse
import json
import shlex
from typing import Any, Dict, List

from compat_config import CompatConfig


def patch_script(config: CompatConfig) -> str:
    """Patch exactly the two runtime dependency declarations."""
    return f'''from pathlib import Path

path = Path('/opt/gpustack-z100-vllm/requirements/common.txt')
lines = path.read_text(encoding='utf-8').splitlines()
numpy_indexes = [index for index, line in enumerate(lines) if line.strip() == 'numpy']
opencv_indexes = [
    index
    for index, line in enumerate(lines)
    if line.strip().startswith('opencv-python-headless')
]
if numpy_indexes != [4]:
    raise SystemExit(f'numpy requirement identity drifted: {{numpy_indexes}}')
if opencv_indexes != [35]:
    raise SystemExit(f'OpenCV requirement identity drifted: {{opencv_indexes}}')
if lines[35] != 'opencv-python-headless >= 4.13.0    # required for video IO':
    raise SystemExit('OpenCV requirement text drifted')
lines[4] = {config.numpy_requirement!r}
lines[35] = {config.opencv_requirement!r}
path.write_text('\\n'.join(lines) + '\\n', encoding='utf-8')
'''


def image_audit_script() -> str:
    """Return the zero-device ABI check executed while building the image."""
    return '''import importlib.metadata

import cv2
import numpy
import torch

try:
    cupy_version = importlib.metadata.version('cupy-cuda12x')
except importlib.metadata.PackageNotFoundError:
    cupy_version = None
if cupy_version is not None:
    raise SystemExit(f'NVIDIA CuPy distribution remains installed: {cupy_version}')
if numpy.__version__ != '1.26.4':
    raise SystemExit(f'NumPy version drifted: {numpy.__version__}')
if cv2.__version__ != '4.11.0':
    raise SystemExit(f'OpenCV version drifted: {cv2.__version__}')
if importlib.metadata.version('opencv-python-headless') != '4.11.0.86':
    raise SystemExit('OpenCV distribution version drifted')
tensor = torch.tensor([1.25, 2.5], dtype=torch.float32)
array = tensor.numpy()
round_trip = torch.from_numpy(array)
if not torch.equal(tensor, round_trip):
    raise SystemExit('Torch and NumPy round trip failed')
requirements = importlib.metadata.requires('vllm') or []
if not any(item.startswith('numpy') for item in requirements):
    raise SystemExit('vLLM NumPy metadata is missing')
if not any(
    item.startswith('opencv-python-headless') and '4.11.0.86' in item
    for item in requirements
):
    raise SystemExit('vLLM OpenCV metadata is stale')
'''


def pip_check_snapshot_script() -> str:
    """Return a deterministic wrapper around the complete pip dependency check."""
    return '''import subprocess
import sys
from pathlib import Path

if len(sys.argv) != 3:
    raise SystemExit('usage: pip-check-snapshot OUTPUT STATUS')
result = subprocess.run(
    [sys.executable, '-m', 'pip', 'check'],
    stdout=subprocess.PIPE,
    stderr=subprocess.STDOUT,
    text=True,
    check=False,
)
lines = sorted({line.strip() for line in result.stdout.splitlines() if line.strip()})
Path(sys.argv[1]).write_text(
    ('\\n'.join(lines) + '\\n') if lines else '',
    encoding='utf-8',
)
Path(sys.argv[2]).write_text(f'{result.returncode}\\n', encoding='utf-8')
'''


def pip_check_compare_script(config: CompatConfig) -> str:
    """Return a comparator that permits only the frozen resolved issues."""
    return f'''import difflib
import sys
from pathlib import Path

if len(sys.argv) != 3:
    raise SystemExit('usage: pip-check-compare BASE CANDIDATE')
base = Path(sys.argv[1]).read_text(encoding='utf-8').splitlines()
candidate = Path(sys.argv[2]).read_text(encoding='utf-8').splitlines()
expected_resolved = {config.expected_resolved_pip_check_issues!r}
missing_expected = [issue for issue in expected_resolved if issue not in base]
expected_candidate = [issue for issue in base if issue not in expected_resolved]
if missing_expected or candidate != expected_candidate:
    sys.stdout.writelines(
        difflib.unified_diff(
            [line + '\\n' for line in base],
            [line + '\\n' for line in candidate],
            fromfile='pip-check-base.txt',
            tofile='pip-check-candidate.txt',
            n=max(len(base), len(candidate)),
        )
    )
    if missing_expected:
        print('missing expected base issues: ' + ' | '.join(missing_expected))
    raise SystemExit('candidate dependency delta differs from the frozen resolution')
for issue in expected_resolved:
    print(f'resolved_pip_check_issue={{issue}}')
'''


def dockerfile(config: CompatConfig) -> str:
    """Return the offline recipe layered on the accepted source image."""
    wheel_paths = ' '.join(
        f'/opt/gpustack-numpy-compat/{wheel["filename"]}' for wheel in config.wheels
    )
    return f'''FROM {config.accepted_base_image}

LABEL {config.owner_label}={config.owner_value} \\
      org.opencontainers.image.base.digest={config.accepted_base_image_id} \\
      org.opencontainers.image.revision={config.source_commit}

COPY wheelhouse/ /opt/gpustack-numpy-compat/
COPY patch-runtime-requirements.py /tmp/patch-runtime-requirements.py
COPY image-audit.py /tmp/image-audit.py
COPY pip-check-snapshot.py /tmp/pip-check-snapshot.py
COPY pip-check-compare.py /tmp/pip-check-compare.py
COPY attention-overlay-target.py /tmp/attention-overlay-target.py

RUN install -d -m 0755 /opt/gpustack-numpy-compat-audit && \\
    cp /tmp/pip-check-compare.py \\
      /opt/gpustack-numpy-compat-audit/pip-check-compare.py && \\
    python3 /tmp/pip-check-snapshot.py \\
      /opt/gpustack-numpy-compat-audit/pip-check-base.txt \\
      /opt/gpustack-numpy-compat-audit/pip-check-base.exit

RUN python3 /tmp/patch-runtime-requirements.py && \\
    python3 -c "import importlib.metadata as m; assert m.version('cupy-cuda12x') == '14.0.1'" && \\
    python3 -m pip uninstall --yes cupy-cuda12x && \\
    printf '%s\\n' 'cupy-cuda12x==14.0.1' \\
      > /opt/gpustack-numpy-compat-audit/removed-distributions.txt && \\
    python3 -m pip install --no-cache-dir --no-index --no-deps \\
      --force-reinstall {wheel_paths} && \\
    cd /opt/gpustack-z100-vllm && \\
    python3 setup.py egg_info --egg-base . && \\
    python3 /tmp/pip-check-snapshot.py \\
      /opt/gpustack-numpy-compat-audit/pip-check-candidate.txt \\
      /opt/gpustack-numpy-compat-audit/pip-check-candidate.exit && \\
    python3 /tmp/pip-check-compare.py \\
      /opt/gpustack-numpy-compat-audit/pip-check-base.txt \\
      /opt/gpustack-numpy-compat-audit/pip-check-candidate.txt && \\
    python3 /tmp/image-audit.py && \\
    vllm --help >/dev/null && \\
    rm -f /tmp/patch-runtime-requirements.py /tmp/image-audit.py \\
      /tmp/pip-check-snapshot.py /tmp/pip-check-compare.py

RUN test "$(sha256sum /opt/gpustack-z100-vllm/{config.attention_overlay_target} | cut -d' ' -f1)" = {config.attention_overlay_source_sha256} && \\
    test "$(sha256sum /tmp/attention-overlay-target.py | cut -d' ' -f1)" = {config.attention_overlay_patched_sha256} && \\
    install -m 0644 /tmp/attention-overlay-target.py /opt/gpustack-z100-vllm/{config.attention_overlay_target} && \\
    rm -f /tmp/attention-overlay-target.py && \\
    test "$(sha256sum /opt/gpustack-z100-vllm/{config.attention_overlay_target} | cut -d' ' -f1)" = {config.attention_overlay_patched_sha256} && \\
    python3 -c "import cv2, numpy; assert numpy.__version__ == '1.26.4'; assert cv2.__version__ == '4.11.0'" && \\
    vllm --help >/dev/null

LABEL io.gpustack.vllm-attention-overlay.sha256={config.attention_overlay_sha256}

ENTRYPOINT []
CMD ["vllm", "--help"]
'''


def isolated_dockerd_command(config: CompatConfig) -> List[str]:
    """Return the isolated daemon argv for the protected source-build cache."""
    return [
        'dockerd',
        f'--host=unix://{config.remote_docker_socket}',
        f'--data-root={config.remote_docker_data}',
        f'--exec-root={config.remote_docker_exec}',
        f'--pidfile={config.remote_docker_pid}',
        '--bridge=none',
        '--iptables=false',
        '--ip-forward=false',
        '--ip-masq=false',
        '--log-level=error',
    ]


def build_command(config: CompatConfig) -> List[str]:
    """Return the offline Docker build argv with no accelerator mapping."""
    return [
        'docker',
        f'--host=unix://{config.remote_docker_socket}',
        'build',
        '--network=none',
        f'--memory={config.build_memory_bytes}',
        f'--label={config.owner_label}={config.owner_value}',
        f'--tag={config.output_image}',
        str(config.remote_build_context),
    ]


def plan_value(config: CompatConfig) -> Dict[str, Any]:
    """Return the reviewable inputs, phases, and isolation boundaries."""
    return {
        'accepted_base_image': config.accepted_base_image,
        'accepted_base_image_id': config.accepted_base_image_id,
        'output_image': config.output_image,
        'source_commit': config.source_commit,
        'requirements_common_sha256': config.requirements_common_sha256,
        'source_overlays': [
            {
                'target': str(config.attention_overlay_target),
                'source_sha256': config.attention_overlay_source_sha256,
                'patch_sha256': config.attention_overlay_sha256,
                'patched_sha256': config.attention_overlay_patched_sha256,
                'application': 'post-numpy1-python-source-replacement',
            }
        ],
        'replacement_requirements': {
            'numpy': config.numpy_requirement,
            'opencv': config.opencv_requirement,
        },
        'removed_distributions': config.removed_distributions,
        'expected_resolved_pip_check_issues': (
            config.expected_resolved_pip_check_issues
        ),
        'dependency_audit': (
            'normalized pip check must equal the accepted base minus only the '
            'frozen resolved issues'
        ),
        'wheels': config.wheels,
        'docker_build_network': 'none',
        'device_mappings': [],
        'recompile_gfx906_extensions': False,
        'main_docker': 'read-only snapshot only',
        'docker_data_root': str(config.remote_docker_data),
        'phases': [
            'pre-mutation-drift-gate',
            'download-and-hash-two-fixed-wheels',
            'start-isolated-dockerd',
            'verify-accepted-base-image-id',
            'build-thin-layer-with-network-none',
            'apply-and-hash-attention-segment-stride-overlay-after-numpy1',
            'pip-and-zero-device-runtime-audit',
            'package-list-and-spdx-sbom',
            'stop-isolated-dockerd-and-post-audit',
        ],
    }


def main() -> None:
    """Print the plan, Dockerfile, or exact dependency patch."""
    parser = argparse.ArgumentParser()
    parser.add_argument('--dockerfile', action='store_true')
    parser.add_argument('--patch-script', action='store_true')
    args = parser.parse_args()
    config = CompatConfig()
    if args.dockerfile:
        print(dockerfile(config), end='')
        return
    if args.patch_script:
        print(patch_script(config), end='')
        return
    value = plan_value(config)
    value['dockerd_argv'] = isolated_dockerd_command(config)
    value['build_argv'] = build_command(config)
    value['build_command'] = shlex.join(value['build_argv'])
    print(json.dumps(value, indent=2, sort_keys=True))


if __name__ == '__main__':
    main()
