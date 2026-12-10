"""Frozen identities for the natural-prompt Z100L differential."""

from pathlib import Path, PurePosixPath
from typing import List

from config import Config


class DifferentialConfig(Config):
    """Isolate the three-stage differential from earlier diagnostics."""

    def __init__(self) -> None:
        super().__init__()
        self.served_model_name = 'z100l-numpy1-natural-qwen25-05b'
        self.container_prefix = 'gpustack-rust-z100l-numpy1-natural'
        self.owner_label = 'io.gpustack.z100l-numpy1-natural-owner'
        self.owner_value = 'm8acc5h-z100l-numpy1-natural'
        self.vllm_port = 23264
        self.remote_root = PurePosixPath(
            '/data/gpustack-rust-worker/z100l-numpy1-natural-differential'
        )
        self.remote_run_root = PurePosixPath(
            '/run/gpustack-rust-z100l-numpy1-natural-differential'
        )
        self.remote_docker_exec = self.remote_run_root / 'docker-exec'
        self.remote_docker_socket = self.remote_run_root / 'docker.sock'
        self.remote_docker_pid = self.remote_run_root / 'dockerd.pid'
        self.preflight_stage = 'M8-ACC.5H-Z100L-numpy1-natural-differential-preflight'
        self.authorization_stage = 'M8-ACC.5H-Z100L-numpy1-natural-differential-window'
        self.result_stage = 'M8-ACC.5H-Z100L-numpy1-natural-differential'

    def probe_files(self) -> List[Path]:
        """Return the shared natural-prompt probe."""
        return [Path(__file__).resolve().parent / 'natural_prompt_probe.py']
