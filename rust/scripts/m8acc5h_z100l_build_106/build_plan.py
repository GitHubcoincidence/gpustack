#!/usr/bin/env python3
"""Render the frozen zero-device gfx906 source-build plan."""

import argparse
import json
import shlex
from typing import Any, Dict

from config import Config


def dockerfile(config: Config) -> str:
    """Return the build recipe pinned to the audited source and base image."""
    return f'''FROM {config.base_image_digest}

ARG MAX_JOBS={config.max_jobs}
ENV PYTORCH_ROCM_ARCH=gfx906 \\
    VLLM_DCU_GCN_ARCH=gfx906 \\
    VLLM_TARGET_DEVICE=rocm \\
    MAX_JOBS=$MAX_JOBS \\
    CMAKE_BUILD_PARALLEL_LEVEL=$MAX_JOBS \\
    SETUPTOOLS_SCM_PRETEND_VERSION={config.source_tag} \\
    PIP_DISABLE_PIP_VERSION_CHECK=1

LABEL {config.owner_label}={config.owner_value} \\
      org.opencontainers.image.revision={config.source_commit}

WORKDIR /opt/gpustack-z100-vllm
COPY source/ /opt/gpustack-z100-vllm/

RUN . /opt/dtk/env.sh >/dev/null 2>&1 && \\
    python3 -m pip install --no-cache-dir --upgrade \\
      -r requirements/dcu-build.txt

RUN git clone {config.triton_repository} /opt/triton-gfx906-src && \\
    cd /opt/triton-gfx906-src && \\
    git checkout --detach {config.triton_commit} && \\
    test "$(git rev-parse HEAD)" = "{config.triton_commit}" && \\
    git apply /opt/gpustack-z100-vllm/tools/dcu/triton-gfx906-3.6.0.patch && \\
    . /opt/dtk/env.sh >/dev/null 2>&1 && \\
    python3 -m pip install . --no-build-isolation --no-deps \\
      --target /opt/triton-gfx906

ENV PYTHONPATH=/opt/triton-gfx906:/opt/gpustack-z100-vllm

RUN . /opt/dtk/env.sh >/dev/null 2>&1 && \\
    python3 setup.py build_ext --inplace && \\
    python3 -m pip install --no-build-isolation --no-deps -e .

RUN . /opt/dtk/env.sh >/dev/null 2>&1 && \\
    python3 -c "import torch, triton, vllm; print(torch.__version__, triton.__version__, vllm.__version__)" && \\
    find vllm -maxdepth 1 -type f -name '*.so' -print -exec sha256sum {{}} \\\;

ENTRYPOINT []
CMD ["vllm", "--help"]
'''


def plan_value(config: Config) -> Dict[str, Any]:
    """Return the auditable phases and isolation boundaries."""
    return {
        'source_commit': config.source_commit,
        'base_image': config.base_image_digest,
        'triton_commit': config.triton_commit,
        'architecture': 'gfx906',
        'max_jobs': config.max_jobs,
        'build_memory_bytes': config.build_memory_bytes,
        'network': 'host during dependency acquisition only',
        'device_mappings': [],
        'main_docker': 'read-only snapshot only',
        'docker_data_root': str(config.remote_docker_data),
        'output_image': config.output_image,
        'phases': [
            'pre-mutation-drift-gate',
            'prepare-protected-build-context',
            'start-isolated-dockerd',
            'pull-fixed-base-digest',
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
        '--network=host',
        f'--memory={config.build_memory_bytes}',
        f'--build-arg=MAX_JOBS={config.max_jobs}',
        f'--label={config.owner_label}={config.owner_value}',
        f'--tag={config.output_image}',
        str(config.remote_root / 'context'),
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
