"""Frozen inputs for the source-built Z100L Runner diagnostic."""

from pathlib import Path, PurePosixPath
from typing import List


class Config:
    """Keep diagnostic identities and host boundaries in one auditable place."""

    def __init__(self) -> None:
        self.repo = Path(__file__).resolve().parents[3]
        self.ssh_key_file = Path(
            '/home/wujiaxing/.local/state/gpustack-rust-worker/'
            'm8acc5h-readonly-access/id_ed25519'
        )
        self.hygon_host = 'root@192.168.10.15'
        self.hygon_hostname = 'openeuler-dcu'

        self.image_tag = 'gpustack/z100l-vllm:gfx906-ea1623ed'
        self.image_id = (
            'sha256:4948dcf6a7682a64ef758b82b32a327bb39a70c03d8548c089736d580b03f892'
        )
        self.image_size_bytes = 87_257_615_965
        self.artifact_root = PurePosixPath(
            '/data/gpustack-rust-worker/z100l-source-build/source-build'
        )
        self.image_archive = self.artifact_root / 'image.tar.gz'
        self.image_archive_bytes = 28_883_153_937
        self.image_archive_sha256 = (
            'b327f839556cbc2e86d3ae353754a7676901a14695bed020de5a348182a2cdde'
        )
        self.artifact_manifest = self.artifact_root / 'artifact-files.sha256'
        self.artifact_manifest_sha256 = (
            '22bdea5ef0936bf2d93f92ab68a0aad29e996705217219a281b95555c8a8dfee'
        )

        self.model_path = PurePosixPath('/data/models/gpupilot-qwen25-05b')
        self.model_manifest = self.repo / 'rust/fixtures/m8acc5h/qwen25-05b.sha256'
        self.model_file_count = 10
        self.model_total_bytes = 999602609
        self.served_model_name = 'z100l-source-qwen25-05b'

        self.accelerator_index = 0
        self.accelerator_stable_id = 'GPU-6f0cb08eb50618c1'
        self.device_paths = [
            PurePosixPath('/dev/kfd'),
            PurePosixPath('/dev/mkfd'),
            PurePosixPath('/dev/dri/card1'),
            PurePosixPath('/dev/dri/renderD128'),
        ]
        self.denied_device_paths = [
            PurePosixPath('/dev/dri/card2'),
            PurePosixPath('/dev/dri/renderD129'),
        ]
        self.hyhal_path = PurePosixPath('/usr/local/hyhal')

        self.container_prefix = 'gpustack-rust-z100l-source'
        self.owner_label = 'io.gpustack.z100l-source-owner'
        self.owner_value = 'm8acc5h-z100l-source'
        self.vllm_port = 23260
        self.remote_root = PurePosixPath(
            '/data/gpustack-rust-worker/z100l-source-diagnostic'
        )
        self.remote_run_root = PurePosixPath(
            '/run/gpustack-rust-z100l-source-diagnostic'
        )
        self.remote_cache = PurePosixPath(
            '/data/gpustack-rust-worker/image-cache/dtk26.04-z100l-source-build'
        )
        self.remote_docker_data = self.remote_cache / 'docker-data'
        self.remote_docker_exec = self.remote_run_root / 'docker-exec'
        self.remote_docker_socket = self.remote_run_root / 'docker.sock'
        self.remote_docker_pid = self.remote_run_root / 'dockerd.pid'
        self.minimum_data_available_bytes = 80_000_000_000
        self.authorization_stage = 'M8-ACC.5H-Z100L-gfx906-runner-diagnostic-window'

    def probe_files(self) -> List[Path]:
        """Return the local probe files copied into the protected run root."""
        directory = Path(__file__).resolve().parent
        return [
            directory / 'torch_triton_probe.py',
            directory / 'rmsnorm_probe.py',
            directory / 'inference_probe.py',
        ]

    def ssh_command(self) -> List[str]:
        """Return the fixed non-interactive SSH transport."""
        return [
            'ssh',
            '-T',
            '-i',
            str(self.ssh_key_file),
            '-o',
            'IdentitiesOnly=yes',
            '-o',
            'BatchMode=yes',
            '-o',
            'ConnectTimeout=30',
            '-o',
            'ConnectionAttempts=1',
            '-o',
            'ServerAliveInterval=15',
            '-o',
            'ServerAliveCountMax=2',
            self.hygon_host,
            'bash',
            '-s',
        ]

    def scp_command(self, source: Path, target: PurePosixPath) -> List[str]:
        """Return the fixed transport used for public diagnostic probes."""
        return [
            'scp',
            '-q',
            '-i',
            str(self.ssh_key_file),
            '-o',
            'IdentitiesOnly=yes',
            '-o',
            'BatchMode=yes',
            str(source),
            f'{self.hygon_host}:{target}',
        ]
