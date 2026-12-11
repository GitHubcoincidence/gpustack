"""Frozen identities for the Segment-stride natural semantic gate."""

from pathlib import Path, PurePosixPath
from typing import List

from attention_kernel_overlay_config import AttentionKernelOverlayConfig


class SegmentStrideSemanticConfig(AttentionKernelOverlayConfig):
    """Bind the accepted Runner candidate to the frozen natural prompts."""

    def __init__(self) -> None:
        super().__init__()
        self.served_model_name = 'z100l-segstride1-natural-qwen25-05b'
        self.container_prefix = 'gpustack-rust-z100l-segstride1-natural'
        self.owner_label = 'io.gpustack.z100l-segstride1-natural-owner'
        self.owner_value = 'm8acc5h-z100l-segstride1-natural'
        self.vllm_port = 23268
        self.remote_root = PurePosixPath(
            '/data/gpustack-rust-worker/z100l-segstride1-natural-semantic'
        )
        # Keep nested containerd socket names below the Linux AF_UNIX limit.
        self.remote_run_root = PurePosixPath('/run/gs-z1-nat-s1')
        self.remote_docker_exec = self.remote_run_root / 'docker-exec'
        self.remote_docker_socket = self.remote_run_root / 'docker.sock'
        self.remote_docker_pid = self.remote_run_root / 'dockerd.pid'
        self.preflight_stage = (
            'M8-ACC.5H-Z100L-numpy1-segstride1-natural-semantic-preflight'
        )
        self.authorization_stage = (
            'M8-ACC.5H-Z100L-numpy1-segstride1-natural-semantic-window'
        )
        self.result_stage = 'M8-ACC.5H-Z100L-numpy1-segstride1-natural-semantic'

    def probe_files(self) -> List[Path]:
        """Return the already accepted natural-prompt probe."""
        return [Path(__file__).resolve().parent / 'natural_prompt_probe.py']
