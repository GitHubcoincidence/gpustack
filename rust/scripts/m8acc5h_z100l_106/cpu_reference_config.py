"""Frozen identities for the zero-device Z100L CPU reference."""

from pathlib import Path, PurePosixPath
from typing import List

from config import Config


class CpuReferenceConfig(Config):
    """Isolate the CPU reference from every DCU diagnostic identity."""

    def __init__(self) -> None:
        super().__init__()
        self.served_model_name = 'z100l-numpy1-cpu-qwen25-05b'
        self.container_prefix = 'gpustack-rust-z100l-numpy1-cpu'
        self.owner_label = 'io.gpustack.z100l-numpy1-cpu-owner'
        self.owner_value = 'm8acc5h-z100l-numpy1-cpu'
        self.vllm_port = 23263
        self.remote_root = PurePosixPath(
            '/data/gpustack-rust-worker/z100l-numpy1-cpu-reference'
        )
        self.remote_run_root = PurePosixPath(
            '/run/gpustack-rust-z100l-numpy1-cpu-reference'
        )
        self.remote_docker_exec = self.remote_run_root / 'docker-exec'
        self.remote_docker_socket = self.remote_run_root / 'docker.sock'
        self.remote_docker_pid = self.remote_run_root / 'dockerd.pid'
        self.preflight_stage = (
            'M8-ACC.5H-Z100L-numpy1-cpu-reference-preflight'
        )
        self.authorization_stage = (
            'M8-ACC.5H-Z100L-numpy1-cpu-reference-window'
        )
        self.result_stage = 'M8-ACC.5H-Z100L-numpy1-cpu-reference'

    def probe_files(self) -> List[Path]:
        """Return the only public probe copied into the CPU container."""
        return [Path(__file__).resolve().parent / 'cpu_reference_probe.py']
