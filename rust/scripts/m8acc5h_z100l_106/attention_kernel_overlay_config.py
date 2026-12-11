"""Frozen identities for the segment-stride Runner kernel differential."""

from pathlib import PurePosixPath

from attention_kernel_config import AttentionKernelConfig


class AttentionKernelOverlayConfig(AttentionKernelConfig):
    """Bind the existing 18-case matrix to the reviewed overlay image."""

    def __init__(self) -> None:
        super().__init__()
        self.image_tag = 'gpustack/z100l-vllm:gfx906-ea1623ed-numpy1-segstride1'
        self.image_id = (
            'sha256:6753bb55fa3528bd68a783c0c636a5c2ad62671b89c596c57af578a9ec420df0'
        )
        self.image_size_bytes = 87_540_465_213
        self.artifact_root = PurePosixPath(
            '/data/gpustack-rust-worker/z100l-numpy1-attention-overlay/build'
        )
        self.artifact_manifest = self.artifact_root / 'artifact-files.sha256'
        self.artifact_manifest_sha256 = (
            '8e2fd87b0da05c9b5efef89dca713d9e7cb4cdd9a8323cd9082f39436e6c9ba9'
        )

        self.served_model_name = 'z100l-numpy1-segstride1-attention-kernel'
        self.container_prefix = 'gpustack-rust-z100l-segstride1-attention-kernel'
        self.owner_label = 'io.gpustack.z100l-segstride1-attention-kernel-owner'
        self.owner_value = 'm8acc5h-z100l-segstride1-attention-kernel'
        self.vllm_port = 23267
        self.remote_root = PurePosixPath(
            '/data/gpustack-rust-worker/'
            'z100l-segstride1-attention-kernel-differential'
        )
        # containerd appends nested socket names under exec-root, so this path
        # must stay well below the Linux Unix-domain socket length limit.
        self.remote_run_root = PurePosixPath('/run/gs-z1-ak-s1')
        self.remote_docker_exec = self.remote_run_root / 'docker-exec'
        self.remote_docker_socket = self.remote_run_root / 'docker.sock'
        self.remote_docker_pid = self.remote_run_root / 'dockerd.pid'
        self.preflight_stage = (
            'M8-ACC.5H-Z100L-numpy1-segstride1-attention-kernel-preflight'
        )
        self.authorization_stage = (
            'M8-ACC.5H-Z100L-numpy1-segstride1-attention-kernel-window'
        )
        self.result_stage = (
            'M8-ACC.5H-Z100L-numpy1-segstride1-attention-kernel-differential'
        )
