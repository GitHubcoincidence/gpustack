"""Frozen inputs for the Z100L Runner compatibility diagnostic."""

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

        self.base_image_tag = (
            'harbor.sourcefind.cn:5443/hcu/admin/base/'
            'vllm:0.8.5-ubuntu22.04-dtk25.04.1-py3.10'
        )
        self.base_image_id = (
            'sha256:4fb54ad6960d23a4166126b5b8186bbc671862e53f8709e70886e11be9d8ffc9'
        )
        self.base_image_digest = (
            'harbor.sourcefind.cn:5443/hcu/admin/base/'
            'vllm@sha256:'
            '92edff609d044adf5e2b7d42828c34df68e50e95aec3476907628bcd6711959b'
        )
        self.base_image_compressed_bytes = 6_633_316_596

        self.model_path = PurePosixPath('/data/models/gpupilot-qwen25-05b')
        self.model_manifest = self.repo / 'rust/fixtures/m8acc5h/qwen25-05b.sha256'
        self.model_file_count = 10
        self.model_total_bytes = 999602609
        self.served_model_name = 'z100l-v085-qwen25-05b'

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

        self.container_prefix = 'gpustack-rust-z100l-v085'
        self.owner_label = 'io.gpustack.z100l-v085-owner'
        self.owner_value = 'm8acc5h-z100l-v085'
        self.vllm_port = 23250
        self.remote_root = PurePosixPath('/data/gpustack-rust-worker/z100l-v085')
        self.remote_run_root = PurePosixPath('/run/gpustack-rust-z100l-v085')
        self.remote_cache = PurePosixPath(
            '/data/gpustack-rust-worker/image-cache/'
            'dtk25.04.1-vllm0.8.5-z100l-v085'
        )
        self.remote_docker_data = self.remote_cache / 'docker-data'
        self.remote_docker_exec = self.remote_run_root / 'docker-exec'
        self.remote_docker_socket = self.remote_run_root / 'docker.sock'
        self.remote_docker_pid = self.remote_run_root / 'dockerd.pid'
        self.authorization_stage = (
            'M8-ACC.5H-Z100L-vLLM-0.8.5-diagnostic-window'
        )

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
