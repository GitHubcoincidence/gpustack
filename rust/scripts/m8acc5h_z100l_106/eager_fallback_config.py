"""Frozen identities for the gfx906 eager-attention diagnostic."""

from pathlib import Path, PurePosixPath
from typing import List

from config import Config


class EagerFallbackConfig(Config):
    """Change only the vLLM unified-attention implementation."""

    def __init__(self) -> None:
        super().__init__()
        self.served_model_name = 'z100l-numpy1-eager-qwen25-05b'
        self.vllm_environment = {
            **self.vllm_environment,
            'VLLM_GFX906_ATTN_EAGER_FALLBACK': '1',
        }
        self.container_prefix = 'gpustack-rust-z100l-numpy1-eager'
        self.owner_label = 'io.gpustack.z100l-numpy1-eager-owner'
        self.owner_value = 'm8acc5h-z100l-numpy1-eager'
        self.vllm_port = 23265
        self.remote_root = PurePosixPath(
            '/data/gpustack-rust-worker/z100l-numpy1-eager-attention'
        )
        self.remote_run_root = PurePosixPath(
            '/run/gpustack-rust-z100l-numpy1-eager-attention'
        )
        self.remote_docker_exec = self.remote_run_root / 'docker-exec'
        self.remote_docker_socket = self.remote_run_root / 'docker.sock'
        self.remote_docker_pid = self.remote_run_root / 'dockerd.pid'
        self.preflight_stage = 'M8-ACC.5H-Z100L-numpy1-eager-attention-preflight'
        self.authorization_stage = 'M8-ACC.5H-Z100L-numpy1-eager-attention-window'
        self.result_stage = 'M8-ACC.5H-Z100L-numpy1-eager-attention'

    def probe_files(self) -> List[Path]:
        """Return the frozen natural-prompt probe."""
        return [Path(__file__).resolve().parent / 'natural_prompt_probe.py']
