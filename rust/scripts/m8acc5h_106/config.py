"""Frozen identities for the Hygon M8-ACC.5H managed vLLM gate."""

from pathlib import Path
from typing import List


class Config:
    """Keep formal resource names and host boundaries in one auditable place."""

    def __init__(self) -> None:
        self.repo = Path(__file__).resolve().parents[3]
        self.binary = self.repo / 'rust/target/debug/gpustack-rs'
        self.server_url = 'http://127.0.0.1:18091/'
        self.server_tailnet_url = 'http://100.107.112.25:18091/'
        self.api_key_file = Path(
            '/home/wujiaxing/.config/gpustack-rust/m8acc3h-management-api-key'
        )
        self.ssh_key_file = Path(
            '/home/wujiaxing/.local/state/gpustack-rust-worker/'
            'm8acc5h-readonly-access/id_ed25519'
        )
        self.hygon_host = 'root@100.72.130.103'
        self.hygon_hostname = 'openeuler-dcu'
        self.hygon_tailnet_ip = '100.72.130.103'
        self.worker_ip = self.hygon_tailnet_ip
        self.worker_ifname = 'tailscale0'
        self.worker_name = 'm8acc5h-dtk-worker-a1'
        self.worker_port = 22150
        self.metrics_port = 22151
        self.cluster_name = 'm8acc5h-dtk-cluster-a1'
        self.cluster_description = 'Isolated M8-ACC.5H Hygon managed vLLM gate'
        self.model_name = 'm8acc5h-qwen25-05b-a1'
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
        self.runner_tag = 'quay.io/gpustack/runner:dtk26.04-vllm0.18.1'
        self.runner_digest = (
            'sha256:e0901159d230171a3091531e35ac7918462ed9c86a895425bf1f92ce50bdd2d4'
        )
        self.runner_image = f'quay.io/gpustack/runner@{self.runner_digest}'
        self.accelerator_backend = 'dtk'
        self.accelerator_index = 0
        self.accelerator_stable_id = 'GPU-6f0cb08eb50618c1'
        self.product_commit = '0d31fdc833c3caad0a0806f1ade8cd2642a5aada'
        self.remote_root = Path('/data/gpustack-rust-worker/m8acc5h')
        self.remote_run_root = Path('/run/gpustack-rust-m8acc5h')
        self.remote_evidence = Path(
            '/data/gpustack-rust-worker/evidence/m8acc5h-formal-a1'
        )
        self.remote_docker_socket = self.remote_run_root / 'docker.sock'
        self.remote_docker_pid = self.remote_run_root / 'dockerd.pid'
        self.remote_docker_data = self.remote_root / 'docker-data'
        self.remote_docker_exec = self.remote_run_root / 'docker-exec'
        self.remote_binary = self.remote_root / 'bin/gpustack-rs'
        self.remote_token_file = self.remote_root / 'registration-token'
        self.remote_worker_data = self.remote_root / 'worker-data'
        self.remote_worker_logs = self.remote_root / 'worker-logs'
        self.remote_worker_pid = self.remote_run_root / 'worker.pid'
        self.remote_worker_stdout = self.remote_root / 'worker.stdout'
        self.remote_worker_stderr = self.remote_root / 'worker.stderr'
        self.authorization_stage = 'M8-ACC.5H-hygon-managed-vllm-window'

    def ssh_command(self) -> List[str]:
        """Return the fixed non-interactive SSH transport without a remote command."""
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
            'ConnectionAttempts=3',
            '-o',
            'ServerAliveInterval=15',
            '-o',
            'ServerAliveCountMax=2',
            self.hygon_host,
            'bash',
            '-s',
        ]

    def scp_command(self, source: Path, target: Path) -> List[str]:
        """Return the fixed transport used only for the frozen Worker binary."""
        return [
            'scp',
            '-q',
            '-i',
            str(self.ssh_key_file),
            '-o',
            'IdentitiesOnly=yes',
            '-o',
            'BatchMode=yes',
            '-o',
            'ConnectTimeout=30',
            '-o',
            'ConnectionAttempts=3',
            str(source),
            f'{self.hygon_host}:{target}',
        ]
