#!/usr/bin/env python3
"""Render the frozen zero-device gfx906 source-build plan."""

import argparse
import json
import shlex
from typing import Any, Dict

from config import Config


def dockerfile(config: Config) -> str:
    """Return the offline recipe pinned to audited source and wheel inputs."""
    return f'''FROM {config.base_image_digest}

ARG MAX_JOBS={config.max_jobs}
ENV PYTORCH_ROCM_ARCH=gfx906 \\
    VLLM_DCU_GCN_ARCH=gfx906 \\
    VLLM_TARGET_DEVICE=rocm \\
    MAX_JOBS=$MAX_JOBS \\
    CMAKE_BUILD_PARALLEL_LEVEL=$MAX_JOBS \\
    TRITON_OFFLINE_BUILD=1 \\
    TRITON_BUILD_PROTON=OFF \\
    LLVM_SYSPATH=/opt/triton-llvm \\
    SETUPTOOLS_SCM_PRETEND_VERSION={config.source_tag} \\
    PIP_DISABLE_PIP_VERSION_CHECK=1 \\
    PIP_NO_INDEX=1 \\
    PIP_FIND_LINKS=/opt/gpustack-dependency-lock/wheelhouse

LABEL {config.owner_label}={config.owner_value} \\
      org.opencontainers.image.revision={config.source_commit} \\
      io.gpustack.triton.revision={config.triton_commit} \\
      io.gpustack.triton-kernels.revision={config.triton_kernels_commit}

WORKDIR /opt/gpustack-z100-vllm
COPY dependency-lock/ /opt/gpustack-dependency-lock/
COPY source/ /opt/gpustack-z100-vllm/
COPY triton-source/ /opt/triton-gfx906-src/
COPY triton-llvm/ /opt/triton-llvm/

RUN cd /opt/gpustack-dependency-lock && \\
    sha256sum -c lock-files.sha256 && \\
    sha256sum -c wheelhouse.sha256 && \\
    python3 -m pip install --no-cache-dir --no-deps --require-hashes \\
      -r resolved-requirements.txt && \\
    python3 -m pip install --no-cache-dir --no-deps --require-hashes \\
      -r vendor-overrides.txt

RUN cd /opt/triton-gfx906-src && \\
    git apply /opt/gpustack-z100-vllm/tools/dcu/triton-gfx906-3.6.0.patch && \\
    . /opt/dtk/env.sh >/dev/null 2>&1 && \\
    python3 -m pip install . --no-build-isolation --no-deps \\
      --target /opt/triton-gfx906

COPY triton-kernels-source/ /opt/triton-kernels-source/

RUN install -d -m 0755 /opt/gpustack-python-compat && \\
    printf '%s\\n' \\
      'import typing' \\
      'import typing_extensions' \\
      '' \\
      'for _name in ("Never", "Self", "Required", "NotRequired", "assert_never"):' \\
      '    if not hasattr(typing, _name):' \\
      '        setattr(typing, _name, getattr(typing_extensions, _name))' \\
      'del _name' \\
      > /opt/gpustack-python-compat/sitecustomize.py

ENV PYTHONPATH=/opt/gpustack-python-compat:/opt/triton-gfx906:/opt/gpustack-z100-vllm
ENV LD_LIBRARY_PATH=/opt/dtk/.hyhal/rocm_smi/lib:$LD_LIBRARY_PATH
ENV TRITON_KERNELS_SRC_DIR=/opt/triton-kernels-source/python/triton_kernels/triton_kernels
SHELL ["/bin/bash", "-c"]

RUN . /opt/dtk/env.sh >/dev/null 2>&1 && \\
    test -f /opt/dtk/.hyhal/include/hsa/hsa.h && \\
    export CMAKE_ARGS="-DHSA_HEADER=/opt/dtk/.hyhal/include" && \\
    python3 setup.py build_ext --inplace && \\
    python3 setup.py egg_info --egg-base .

# DTK vendor Torch has no ABI-compatible vision or audio wheels. The frozen
# source provides an import-only shim for the explicitly text-only runner.
RUN python3 -m pip uninstall --yes torchvision torchaudio && \\
    python3 -c 'from pathlib import Path; source=Path("tools/dcu/install_torchvision_shim.sh"); lines=source.read_text(encoding="utf-8").splitlines(); start=next(index for index, line in enumerate(lines) if line.endswith("bash -s <<" + chr(39) + "INNER" + chr(39))) + 1; end=lines.index("INNER", start); Path("/tmp/install-torchvision-shim.sh").write_text("\\n".join(lines[start:end]) + "\\n", encoding="utf-8")' && \\
    SP="$(python3 -c 'import sysconfig; print(sysconfig.get_paths()["purelib"])')" \\
      bash /tmp/install-torchvision-shim.sh && \\
    rm -f /tmp/install-torchvision-shim.sh && \\
    python3 -c "import importlib.metadata as m, torchvision; assert torchvision.__version__ == '0.0.0+shim'; assert torchvision.__shim__ is True; forbidden={{'torchvision','torchaudio'}}; assert not any((item.metadata.get('Name') or '').lower() in forbidden for item in m.distributions())"

RUN printf '%s\\n' \\
      '#!/usr/bin/env bash' \\
      'set -o errexit -o nounset -o pipefail' \\
      'exec python3 -m vllm.entrypoints.cli.main "$@"' \\
      > /usr/local/bin/vllm && \\
    chmod 0755 /usr/local/bin/vllm

COPY attention-overlay-target.py /tmp/attention-overlay-target.py
RUN test "$(sha256sum /opt/gpustack-z100-vllm/{config.attention_overlay_target} | cut -d' ' -f1)" = {config.attention_overlay_source_sha256} && \\
    test "$(sha256sum /tmp/attention-overlay-target.py | cut -d' ' -f1)" = {config.attention_overlay_patched_sha256} && \\
    install -m 0644 /tmp/attention-overlay-target.py /opt/gpustack-z100-vllm/{config.attention_overlay_target} && \\
    rm -f /tmp/attention-overlay-target.py && \\
    test "$(sha256sum /opt/gpustack-z100-vllm/{config.attention_overlay_target} | cut -d' ' -f1)" = {config.attention_overlay_patched_sha256}

LABEL io.gpustack.vllm-attention-overlay.sha256={config.attention_overlay_sha256}

RUN . /opt/dtk/env.sh >/dev/null 2>&1 && \\
    test "$(command -v vllm)" = /usr/local/bin/vllm && \\
    python3 -c "import typing, typing_extensions; names=('Never','Self','Required','NotRequired','assert_never'); assert all(getattr(typing, name) is getattr(typing_extensions, name) for name in names)" && \\
    vllm --help >/dev/null && \\
    python3 -c "import importlib.metadata as m, pathlib, torch, triton, vllm; root=pathlib.Path('/opt/gpustack-z100-vllm'); module=pathlib.Path(vllm.__file__).resolve(); metadata=pathlib.Path(m.distribution('vllm').locate_file('')).resolve(); assert root in module.parents; assert metadata == root; print(torch.__version__, triton.__version__, vllm.__version__, m.version('vllm'))" && \\
    find vllm -maxdepth 1 -type f -name '*.so' -print -exec sha256sum {{}} \\;

ENTRYPOINT []
CMD ["vllm", "--help"]
'''


def plan_value(config: Config) -> Dict[str, Any]:
    """Return the auditable phases and isolation boundaries."""
    return {
        'source_commit': config.source_commit,
        'source_overlays': [
            {
                'target': str(config.attention_overlay_target),
                'source_sha256': config.attention_overlay_source_sha256,
                'patch_sha256': config.attention_overlay_sha256,
                'patched_sha256': config.attention_overlay_patched_sha256,
                'application': 'late-layer-python-source-replacement',
            }
        ],
        'base_image': config.base_image_digest,
        'triton_commit': config.triton_commit,
        'triton_kernels_commit': config.triton_kernels_commit,
        'triton_kernels_archive': {
            'url': config.triton_kernels_archive_url,
            'bytes': config.triton_kernels_archive_bytes,
            'sha256': config.triton_kernels_archive_sha256,
        },
        'triton_llvm_commit': config.triton_llvm_commit,
        'triton_llvm_archive': {
            'url': config.triton_llvm_archive_url,
            'bytes': config.triton_llvm_archive_bytes,
            'sha256': config.triton_llvm_archive_sha256,
            'chunk_bytes': config.triton_llvm_chunk_bytes,
            'parallelism': config.triton_llvm_download_parallelism,
        },
        'architecture': 'gfx906',
        'triton_codegen_backends': ['nvidia', 'amd'],
        'vllm_build_shell': '/bin/bash -c',
        'rocm_smi_library_path': '/opt/dtk/.hyhal/rocm_smi/lib',
        'hsa_header_path': '/opt/dtk/.hyhal/include',
        'python310_typing_compat': [
            'Never',
            'Self',
            'Required',
            'NotRequired',
            'assert_never',
        ],
        'torchvision_compatibility': {
            'mode': 'frozen-source-text-only-shim',
            'multimodal': 'unsupported-fail-closed',
            'source': 'tools/dcu/install_torchvision_shim.sh',
        },
        'max_jobs': config.max_jobs,
        'build_memory_bytes': config.build_memory_bytes,
        'source_acquisition_network': (
            'host before Docker build for fixed Triton, LLVM, and '
            'triton_kernels archives'
        ),
        'docker_build_network': 'none',
        'device_mappings': [],
        'main_docker': 'read-only snapshot only',
        'docker_data_root': str(config.remote_docker_data),
        'output_image': config.output_image,
        'phases': [
            'pre-mutation-drift-gate',
            'prepare-protected-build-context',
            'start-isolated-dockerd',
            'verify-cached-base-digest-and-dependency-lock',
            'acquire-and-hash-fixed-triton-and-llvm-inputs',
            'acquire-and-hash-fixed-triton-kernels-input',
            'apply-and-hash-attention-segment-stride-overlay',
            'build-with-zero-device-mappings',
            'package-and-audit-image',
            'stop-isolated-dockerd-and-post-audit',
        ],
    }


def isolated_dockerd_command(config: Config) -> list[str]:
    """Return the daemon argv used only by the future mutating executor."""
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
    ]


def build_command(config: Config) -> list[str]:
    """Return the future Docker build argv without any accelerator access."""
    return [
        'docker',
        f'--host=unix://{config.remote_docker_socket}',
        'build',
        '--network=none',
        f'--memory={config.build_memory_bytes}',
        f'--build-arg=MAX_JOBS={config.max_jobs}',
        f'--label={config.owner_label}={config.owner_value}',
        f'--tag={config.output_image}',
        str(config.remote_build_context),
    ]


def main() -> None:
    """Print one deterministic plan or Dockerfile for review."""
    parser = argparse.ArgumentParser()
    parser.add_argument('--dockerfile', action='store_true')
    args = parser.parse_args()
    config = Config()
    if args.dockerfile:
        print(dockerfile(config), end='')
        return
    value = plan_value(config)
    value['dockerd_argv'] = isolated_dockerd_command(config)
    value['build_argv'] = build_command(config)
    value['build_command'] = shlex.join(value['build_argv'])
    print(json.dumps(value, indent=2, sort_keys=True))


if __name__ == '__main__':
    main()
