"""Frozen inputs for the Z100L gfx906 source-build preflight."""

from pathlib import Path, PurePosixPath
from typing import Dict, List


class Config:
    """Keep source, image, and remote build identities in one place."""

    def __init__(self) -> None:
        self.repo = Path(__file__).resolve().parents[3]
        self.ssh_key_file = Path(
            '/home/wujiaxing/.local/state/gpustack-rust-worker/'
            'm8acc5h-readonly-access/id_ed25519'
        )
        self.hygon_host = 'root@192.168.10.15'
        self.hygon_hostname = 'openeuler-dcu'

        self.source_root = PurePosixPath('/data/gpustack-rust-worker/z100-vllm-source')
        self.source_commit = 'ea1623ed98d4b08d25b0154c54e5d81e3a126cdc'
        self.source_tag = '0.1.3'
        self.source_version = '0.1.0.dev0'
        self.source_hashes: Dict[str, str] = {
            'LICENSE': 'c71d239df91726fc519c6eb72d318ec65820627232b2f796219e87dcf35d0ab4',
            'NOTICE': '11cb646a1a2858890521e22cd9753d237d323bf33cbdc662a69d032f2a2e3a86',
            'requirements/dcu-build.txt': (
                'faaaf6f0b5923fa31aaf9889b5f1656eb5ce3e5aee7b742b8c09257ef0a1b0c0'
            ),
            'requirements/dcu.txt': (
                '31f1045bd994196b75dadbd084d5cd40d420be58199792eb1b87855828726238'
            ),
            'requirements/common.txt': (
                'fc28cf66d8a34f6d96e3b9cbbf825057926b8ba8ec9371dd2cc2920c5e053710'
            ),
            'tools/dcu/triton-gfx906-3.6.0.patch': (
                '1a77af76fc6557a4b8039a593416fbee20b6eb6985c60305111bc99528294e28'
            ),
            'tools/dcu/install_torchvision_shim.sh': (
                '8d83b6ab30c529fdeeadd63c9dc6f921731ce9ac64f4e548ad21bf05412ded74'
            ),
            'tools/dcu/env.sh': (
                '22f9a0ff3d4aec31dbf998d5e4326c1061ad8489f6e199dbb06afe5193545a88'
            ),
            'setup.py': (
                '338eac5fc65b6a7fabe77e418ef9b04b95743151a705be4ac837f425bfaa7752'
            ),
            'CMakeLists.txt': (
                '7712ef1e9fa28c7a0aec506788d3f170b80b080b4aca0e560b3030eb064579f3'
            ),
            'vllm/v1/attention/ops/triton_unified_attention.py': (
                'a0ab1ecf6128b9091f6c1c7cf650758093bc6ed597bf6238d760f4a16bf5758a'
            ),
        }
        self.attention_overlay_path = (
            Path(__file__).resolve().parent
            / 'overlays'
            / 'vllm-unified-attention-segment-stride.patch'
        )
        self.attention_overlay_target = PurePosixPath(
            'vllm/v1/attention/ops/triton_unified_attention.py'
        )
        self.attention_overlay_source_sha256 = self.source_hashes[
            str(self.attention_overlay_target)
        ]
        self.attention_overlay_sha256 = (
            '5fbfd29d073b1ffae82b8e2e30f35e6e102495bd671222cb046e3ccbf6dfb8f1'
        )
        self.attention_overlay_patched_sha256 = (
            '8e58fb53faecc16716c13d73f8982337304eb07fffecd113cec2ce438374dfe0'
        )

        self.base_image_digest = (
            'harbor.sourcefind.cn:5443/dcu/admin/base/custom@sha256:'
            'd1c08bf30382f6d8f49e0ad7130ceb4e3a31484ce4bdd3b1aeb7787b5d2fb14e'
        )
        self.base_image_id = (
            'sha256:7c705c792272632949e3073c5b4e49b7575a991c9fe6fef7efe1ae0ffae6c940'
        )
        self.base_image_layers = 35
        self.base_image_compressed_bytes = 19_074_775_146

        self.triton_repository = 'https://github.com/triton-lang/triton.git'
        self.triton_commit = '7c56a5e40f7fd928dfd5c72902d5def0097db73a'
        self.triton_archive_url = (
            'https://codeload.github.com/triton-lang/triton/tar.gz/'
            f'{self.triton_commit}'
        )
        self.triton_archive_bytes = 6_613_750
        self.triton_archive_sha256 = (
            '8ba190385454224199d1561f0330f88bcf4df5097973fffb9980b82082e1822f'
        )
        self.triton_llvm_commit = 'f6ded0be897e2878612dd903f7e8bb85448269e5'
        self.triton_llvm_archive_url = (
            'https://oaitriton.blob.core.windows.net/public/llvm-builds/'
            'llvm-f6ded0be-ubuntu-x64.tar.gz'
        )
        self.triton_llvm_archive_bytes = 1_234_838_471
        self.triton_llvm_archive_sha256 = (
            '7c1a2eb0a80c216f7e44e436e2293cd94bdaded31c1710013b8a4753995227f3'
        )
        self.triton_llvm_chunk_bytes = 8_388_608
        self.triton_llvm_download_parallelism = 16
        self.triton_kernels_repository = 'https://github.com/ROCm/triton'
        self.triton_kernels_commit = '669b31acc1dd1b3fd93286afd5db67f65d9f7557'
        self.triton_kernels_archive_url = (
            'https://codeload.github.com/ROCm/triton/tar.gz/'
            f'{self.triton_kernels_commit}'
        )
        self.triton_kernels_archive_bytes = 7_713_147
        self.triton_kernels_archive_sha256 = (
            '81849d1a06ae9c6ed272cbf5fbc7857f6be943b229f72440150217d50ed49d7f'
        )
        self.torch_wheel_url = (
            'https://download.sourcefind.cn:65024/directlink/4/pytorch/'
            'DAS1.8.5/torch-2.11.0+das.opt1.dtk2604.2608241728.gfb4aa7-'
            'cp310-cp310-manylinux_2_28_x86_64.whl'
        )
        self.torch_wheel_bytes = 1_215_468_925
        self.vendor_triton_wheel_url = (
            'https://download.sourcefind.cn:65024/directlink/4/triton/'
            'DAS1.8.5/triton-3.6.0+das185.dtk2604.torch2100.'
            '2608131719.gb796b1-cp310-cp310-manylinux_2_27_x86_64.'
            'manylinux_2_28_x86_64.whl'
        )
        self.vendor_triton_wheel_bytes = 120_053_194

        self.minimum_data_available_bytes = 220_000_000_000
        self.minimum_memory_available_bytes = 12_000_000_000
        self.max_jobs = 4
        self.build_memory_bytes = 12_884_901_888
        self.output_image = 'gpustack/z100l-vllm:gfx906-ea1623ed-segstride1'
        self.owner_label = 'io.gpustack.z100l-source-build'
        self.owner_value = 'ea1623ed98d4-gfx906'

        self.remote_root = PurePosixPath(
            '/data/gpustack-rust-worker/z100l-source-build'
        )
        self.remote_run_root = PurePosixPath(
            '/run/gpustack-rust-z100l-source-build-segstride1'
        )
        self.remote_cache = PurePosixPath(
            '/data/gpustack-rust-worker/image-cache/dtk26.04-z100l-source-build'
        )
        self.remote_docker_data = self.remote_cache / 'docker-data'
        self.remote_docker_exec = self.remote_run_root / 'docker-exec'
        self.remote_docker_socket = self.remote_run_root / 'docker.sock'
        self.remote_docker_pid = self.remote_run_root / 'dockerd.pid'
        self.remote_lock = self.remote_root / 'dependency-lock'
        self.remote_lock_temp = self.remote_root / '.dependency-lock.tmp'
        self.remote_build = self.remote_root / 'source-build-segstride1'
        self.remote_build_temp = self.remote_root / '.source-build-segstride1.tmp'
        self.remote_build_context = self.remote_build_temp / 'context'
        self.remote_build_artifacts = self.remote_build_temp / 'artifacts'
        self.lock_container_name = 'gpustack-z100l-source-lock'
        self.build_container_name = 'gpustack-z100l-segstride1-source-audit'
        self.minimum_post_lock_available_bytes = 120_000_000_000
        self.minimum_post_build_available_bytes = 40_000_000_000
        self.authorization_stage = 'M8-ACC.5H-Z100L-gfx906-dependency-lock'
        self.source_build_authorization_stage = (
            'M8-ACC.5H-Z100L-gfx906-attention-segstride1-offline-build'
        )

    def tool_files(self) -> List[Path]:
        """Return the source files that define this build harness."""
        directory = Path(__file__).resolve().parent
        return sorted(
            [
                *directory.glob('*.py'),
                *directory.glob('*.sh'),
                self.attention_overlay_path,
            ],
            key=lambda path: path.name,
        )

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
