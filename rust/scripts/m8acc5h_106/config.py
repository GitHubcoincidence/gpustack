"""Frozen identities for the Hygon M8-ACC.5H managed vLLM gate."""

from pathlib import Path
from typing import List


class Config:
    """Keep formal resource names and host boundaries in one auditable place."""

    def __init__(self) -> None:
        self.repo = Path(__file__).resolve().parents[3]
        self.binary = self.repo / 'rust/target/release/gpustack-rs'
        self.binary_copy_timeout = 600
        self.server_port = 18091
        self.server_url = f'http://127.0.0.1:{self.server_port}/'
        self.remote_server_url = 'http://127.0.0.1:28091/'
        self.remote_server_port = 28091
        self.remote_server_socket = Path('/run/gpustack-m8acc5h-server-forward.sock')
        self.api_key_file = Path(
            '/home/wujiaxing/.config/gpustack-rust/m8acc5h-management-api-key'
        )
        self.ssh_key_file = Path(
            '/home/wujiaxing/.local/state/gpustack-rust-worker/'
            'm8acc5h-readonly-access/id_ed25519'
        )
        self.ssh_control_path = Path('/home/wujiaxing/.ssh/gpustack-m8acc5h-control')
        self.ssh_master_attempts = 5
        self.ssh_master_retry_delay = 15
        self.ssh_stability_samples = 5
        self.ssh_stability_interval = 30
        self.hygon_host = 'root@192.168.10.15'
        self.hygon_hostname = 'openeuler-dcu'
        self.worker_ip = '192.168.10.15'
        self.worker_ifname = 'enp1s0'
        self.worker_name = 'm8acc5h-z100l-worker-a6'
        self.worker_port = 22150
        self.metrics_port = 22151
        self.cluster_name = 'm8acc5h-z100l-cluster-a6'
        self.cluster_description = (
            'Isolated M8-ACC.5H Z100L Segment-stride managed vLLM gate'
        )
        self.model_name = 'm8acc5h-z100l-qwen25-05b-a6'
        self.model_path = Path('/data/models/gpupilot-qwen25-05b')
        self.model_file_count = 10
        self.model_total_bytes = 999602609
        self.model_weight_sha256 = (
            'fdf756fa7fcbe7404d5c60e26bff1a0c8b8aa1f72ced49e7dd0210fe288fb7fe'
        )
        self.model_manifest = self.repo / 'rust/fixtures/m8acc5h/qwen25-05b.sha256'
        self.model_metadata = (
            self.repo / 'rust/fixtures/m8acc5h/qwen25-05b.metadata.json'
        )
        self.runner_tag = 'gpustack/z100l-vllm:gfx906-ea1623ed-numpy1-segstride1'
        self.runner_image = (
            'sha256:6753bb55fa3528bd68a783c0c636a5c2ad62671b89c596c57af578a9ec420df0'
        )
        self.runner_size_bytes = 87_540_465_213
        self.runner_artifact_root = Path(
            '/data/gpustack-rust-worker/z100l-numpy1-attention-overlay/build'
        )
        self.runner_artifact_manifest = (
            self.runner_artifact_root / 'artifact-files.sha256'
        )
        self.runner_artifact_manifest_sha256 = (
            '8e2fd87b0da05c9b5efef89dca713d9e7cb4cdd9a8323cd9082f39436e6c9ba9'
        )
        self.minimum_data_available_bytes = 80_000_000_000
        self.accelerator_backend = 'dtk'
        self.accelerator_index = 0
        self.accelerator_stable_id = 'GPU-6f0cb08eb50618c1'
        self.product_commit = '0d31fdc833c3caad0a0806f1ade8cd2642a5aada'
        self.remote_root = Path(
            '/data/gpustack-rust-worker/m8acc5h-z100l-segstride1-managed-a6'
        )
        self.remote_run_root = Path('/run/gs-z1-mgd-a6')
        self.remote_evidence = Path(
            '/data/gpustack-rust-worker/evidence/'
            'm8acc5h-z100l-segstride1-managed-formal-a6'
        )
        self.remote_docker_socket = self.remote_run_root / 'docker.sock'
        self.remote_docker_pid = self.remote_run_root / 'dockerd.pid'
        self.remote_docker_cache = Path(
            '/data/gpustack-rust-worker/image-cache/' 'dtk26.04-z100l-source-build'
        )
        self.remote_docker_data = self.remote_docker_cache / 'docker-data'
        self.remote_docker_exec = self.remote_run_root / 'docker-exec'
        self.remote_binary = self.remote_root / 'bin/gpustack-rs'
        self.remote_binary_partial = self.remote_root / 'bin/.gpustack-rs.partial'
        self.proxy_script = Path(__file__).resolve().parent / 'loopback_proxy.py'
        self.remote_proxy_script = self.remote_root / 'bin/loopback_proxy.py'
        self.remote_proxy_script_partial = (
            self.remote_root / 'bin/.loopback_proxy.py.partial'
        )
        self.remote_proxy_pid = self.remote_run_root / 'server-proxy.pid'
        self.remote_proxy_stdout = self.remote_root / 'server-proxy.stdout'
        self.remote_proxy_stderr = self.remote_root / 'server-proxy.stderr'
        self.remote_token_file = self.remote_root / 'registration-token'
        self.remote_worker_data = self.remote_root / 'worker-data'
        self.remote_worker_logs = self.remote_root / 'worker-logs'
        self.remote_worker_pid = self.remote_run_root / 'worker.pid'
        self.remote_worker_stdout = self.remote_root / 'worker.stdout'
        self.remote_worker_stderr = self.remote_root / 'worker.stderr'
        self.authorization_stage = (
            'M8-ACC.5H-Z100L-numpy1-segstride1-managed-vllm-window'
        )

    def ssh_common_options(self) -> List[str]:
        """Return the identity, timeout, and keepalive options shared by SSH tools."""
        return [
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
        ]

    def ssh_command(self) -> List[str]:
        """Return the fixed non-interactive SSH transport without a remote command."""
        return [
            'ssh',
            '-T',
            *self.ssh_common_options(),
            '-o',
            f'ControlPath={self.ssh_control_path}',
            '-o',
            'ControlMaster=no',
            self.hygon_host,
            'bash',
            '-s',
        ]

    def ssh_direct_command(self) -> List[str]:
        """Return an SSH command that cannot reuse the formal control socket."""
        return [
            'ssh',
            '-T',
            *self.ssh_common_options(),
            '-o',
            'ControlMaster=no',
            '-o',
            'ControlPath=none',
            self.hygon_host,
            'bash',
            '-s',
        ]

    def ssh_master_start_command(self) -> List[str]:
        """Start the single bounded control connection used by a formal stage."""
        return [
            'ssh',
            '-M',
            '-N',
            '-f',
            *self.ssh_common_options(),
            '-o',
            f'ControlPath={self.ssh_control_path}',
            '-o',
            'ControlMaster=yes',
            '-o',
            'ControlPersist=no',
            '-o',
            'ExitOnForwardFailure=yes',
            '-o',
            'StreamLocalBindUnlink=no',
            '-R',
            f'{self.remote_server_socket}:127.0.0.1:{self.server_port}',
            self.hygon_host,
        ]

    def ssh_master_command(self, operation: str) -> List[str]:
        """Build a local control operation for the fixed master connection."""
        return [
            'ssh',
            *self.ssh_common_options(),
            '-o',
            f'ControlPath={self.ssh_control_path}',
            '-O',
            operation,
            self.hygon_host,
        ]

    def scp_command(self, source: Path, target: Path) -> List[str]:
        """Return the fixed transport used only for the frozen Worker binary."""
        return [
            'scp',
            '-C',
            '-q',
            *self.ssh_common_options(),
            '-o',
            f'ControlPath={self.ssh_control_path}',
            '-o',
            'ControlMaster=no',
            str(source),
            f'{self.hygon_host}:{target}',
        ]
