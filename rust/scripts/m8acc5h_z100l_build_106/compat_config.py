"""Frozen inputs for the Z100L NumPy ABI compatibility layer."""

from pathlib import Path, PurePosixPath
from typing import Dict, List

from config import Config as SourceBuildConfig


class CompatConfig(SourceBuildConfig):
    """Keep the accepted base image and replacement wheels immutable."""

    def __init__(self) -> None:
        super().__init__()
        self.accepted_base_image = 'gpustack/z100l-vllm:gfx906-ea1623ed'
        self.accepted_base_image_id = (
            'sha256:4948dcf6a7682a64ef758b82b32a327bb39a70c03d8548c089736d580b03f892'
        )
        self.output_image = 'gpustack/z100l-vllm:gfx906-ea1623ed-numpy1-segstride1'
        self.owner_label = 'io.gpustack.z100l-numpy1-attention-overlay'
        self.owner_value = 'ea1623ed98d4-numpy1-segstride1'
        self.build_memory_bytes = 4_294_967_296
        self.minimum_memory_available_bytes = 4_294_967_296
        self.minimum_data_available_bytes = 30_000_000_000
        self.minimum_post_build_available_bytes = 25_000_000_000

        self.attention_overlay_path = (
            Path(__file__).resolve().parent
            / 'overlays'
            / 'vllm-unified-attention-segment-stride.patch'
        )
        self.attention_overlay_target = PurePosixPath(
            'vllm/v1/attention/ops/triton_unified_attention.py'
        )
        self.attention_overlay_source_sha256 = (
            'a0ab1ecf6128b9091f6c1c7cf650758093bc6ed597bf6238d760f4a16bf5758a'
        )
        self.attention_overlay_sha256 = (
            '5b968f4cc3caf025a4d6b1656f9d6fe17fbb74357c7dd9c2c21ba71048c109a5'
        )
        self.attention_overlay_patched_sha256 = (
            '8e58fb53faecc16716c13d73f8982337304eb07fffecd113cec2ce438374dfe0'
        )

        self.requirements_common = self.source_root / 'requirements/common.txt'
        self.requirements_common_sha256 = self.source_hashes['requirements/common.txt']
        self.numpy_requirement = 'numpy == 1.26.4'
        self.opencv_requirement = (
            'opencv-python-headless == 4.11.0.86    # required for video IO'
        )
        self.removed_distributions: Dict[str, str] = {'cupy-cuda12x': '14.0.1'}
        self.expected_resolved_pip_check_issues: List[str] = [
            (
                'amd-quark 0.11.1 has requirement numpy<=2.1.3, '
                'but you have numpy 2.2.6.'
            ),
            (
                'cupy 12.3.0 has requirement numpy<1.29,>=1.20, '
                'but you have numpy 2.2.6.'
            ),
        ]
        self.wheels: List[Dict[str, object]] = [
            {
                'name': 'numpy',
                'version': '1.26.4',
                'filename': (
                    'numpy-1.26.4-cp310-cp310-manylinux_2_17_x86_64.'
                    'manylinux2014_x86_64.whl'
                ),
                'url': (
                    'https://files.pythonhosted.org/packages/4b/d7/'
                    'ecf66c1cd12dc28b4040b15ab4d17b773b87fa9d29ca16125de01adb36cd/'
                    'numpy-1.26.4-cp310-cp310-manylinux_2_17_x86_64.'
                    'manylinux2014_x86_64.whl'
                ),
                'bytes': 18_240_889,
                'sha256': (
                    'ffa75af20b44f8dba823498024771d5ac50620e6915abac414251bd971b4529f'
                ),
            },
            {
                'name': 'opencv-python-headless',
                'version': '4.11.0.86',
                'filename': (
                    'opencv_python_headless-4.11.0.86-cp37-abi3-'
                    'manylinux_2_17_x86_64.manylinux2014_x86_64.whl'
                ),
                'url': (
                    'https://files.pythonhosted.org/packages/dd/5c/'
                    'c139a7876099916879609372bfa513b7f1257f7f1a908b0bdc1c2328241b/'
                    'opencv_python_headless-4.11.0.86-cp37-abi3-'
                    'manylinux_2_17_x86_64.manylinux2014_x86_64.whl'
                ),
                'bytes': 49_969_856,
                'sha256': (
                    '0e0a27c19dd1f40ddff94976cfe43066fbbe9dfbb2ec1907d66c19caef42a57b'
                ),
            },
        ]

        self.accepted_source_build = PurePosixPath(
            '/data/gpustack-rust-worker/z100l-source-build/source-build'
        )
        self.accepted_source_artifact_hashes: Dict[str, str] = {
            'artifact-files.sha256': (
                '22bdea5ef0936bf2d93f92ab68a0aad29e996705217219a281b95555c8a8dfee'
            ),
            'image-identity.txt': (
                '6ac6251abf23ee917f9fee04a19141f8bdd58181575a0bbd035d4b9c07a83ee3'
            ),
            'runtime-versions.json': (
                '3e51b5f7648429080a9104df4f0faa1e6bd8b235b1793a19febb9fbd4330a954'
            ),
            'sbom.spdx.json': (
                'a79edffa9d85c19f8f115751e5b73714850782080f900929581da407c099011f'
            ),
        }
        self.remote_root = PurePosixPath(
            '/data/gpustack-rust-worker/z100l-numpy1-attention-overlay'
        )
        self.remote_run_root = PurePosixPath(
            '/run/gpustack-rust-z100l-numpy1-attention-overlay'
        )
        # The accepted image already exists in this protected Docker data root.
        self.remote_cache = PurePosixPath(
            '/data/gpustack-rust-worker/image-cache/dtk26.04-z100l-source-build'
        )
        self.remote_docker_data = self.remote_cache / 'docker-data'
        self.remote_docker_exec = self.remote_run_root / 'docker-exec'
        self.remote_docker_socket = self.remote_run_root / 'docker.sock'
        self.remote_docker_pid = self.remote_run_root / 'dockerd.pid'
        self.remote_build = self.remote_root / 'build'
        self.remote_build_temp = self.remote_root / '.build.tmp'
        self.remote_build_context = self.remote_build_temp / 'context'
        self.remote_build_artifacts = self.remote_build_temp / 'artifacts'
        self.build_container_name = 'gpustack-z100l-numpy1-segstride1-audit'
        self.authorization_stage = (
            'M8-ACC.5H-Z100L-numpy1-attention-segstride1-offline-build'
        )

    def compat_tool_files(self) -> List[Path]:
        """Return only files that define the thin compatibility build."""
        directory = Path(__file__).resolve().parent
        return sorted(
            [
                directory / 'config.py',
                directory / 'support.py',
                directory / 'attention_stride_overlay.py',
                self.attention_overlay_path,
                *directory.glob('compat_*.py'),
                *directory.glob('compat-*.sh'),
            ],
            key=lambda path: path.name,
        )
