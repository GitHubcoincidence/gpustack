"""Frozen identities for the Qwen2.5 attention-kernel differential."""

from pathlib import Path, PurePosixPath
from typing import Dict, List

from config import Config


class AttentionKernelConfig(Config):
    """Isolate the real model attention shape without loading model weights."""

    def __init__(self) -> None:
        super().__init__()
        self.container_prefix = 'gpustack-rust-z100l-attention-kernel'
        self.owner_label = 'io.gpustack.z100l-attention-kernel-owner'
        self.owner_value = 'm8acc5h-z100l-attention-kernel'
        self.vllm_port = 23266
        self.remote_root = PurePosixPath(
            '/data/gpustack-rust-worker/z100l-attention-kernel-differential'
        )
        self.remote_run_root = PurePosixPath(
            '/run/gpustack-rust-z100l-attention-kernel-differential'
        )
        self.remote_docker_exec = self.remote_run_root / 'docker-exec'
        self.remote_docker_socket = self.remote_run_root / 'docker.sock'
        self.remote_docker_pid = self.remote_run_root / 'dockerd.pid'
        self.preflight_stage = 'M8-ACC.5H-Z100L-attention-kernel-preflight'
        self.authorization_stage = 'M8-ACC.5H-Z100L-attention-kernel-window'
        self.result_stage = 'M8-ACC.5H-Z100L-attention-kernel-differential'

        self.seed = 20261211
        self.query_heads = 14
        self.kv_heads = 2
        self.head_size = 64
        self.block_size = 16
        self.prefill_query_length = 43
        self.decode_kv_lengths = [44, 128, 512, 2048]
        self.runs_per_case = 3
        self.tolerances: Dict[str, Dict[str, float]] = {
            'bfloat16': {'atol': 0.03, 'rtol': 0.03},
            'float16': {'atol': 0.001, 'rtol': 0.001},
        }

    def probe_files(self) -> List[Path]:
        """Return the model-free kernel probe staged into the container."""
        return [Path(__file__).resolve().parent / 'attention_kernel_probe.py']
