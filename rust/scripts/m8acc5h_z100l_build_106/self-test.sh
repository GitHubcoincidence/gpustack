#!/usr/bin/env bash
set -o errexit -o nounset -o pipefail

umask 077

readonly SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
readonly REPO_ROOT="$(cd "$SCRIPT_DIR/../../.." && pwd -P)"
# shellcheck disable=SC1091
source "$REPO_ROOT/hack/lib/init.sh"

printf '[1/4] Python and shell syntax\n'
python3 - "$SCRIPT_DIR" <<'PY'
import sys
from pathlib import Path

for path in Path(sys.argv[1]).glob('*.py'):
    compile(path.read_text(encoding='utf-8'), str(path), 'exec')
PY
for script in "$SCRIPT_DIR"/*.sh; do
  bash -n "$script"
done

printf '[2/4] frozen identities\n'
python3 - "$SCRIPT_DIR" <<'PY'
import sys

sys.path.insert(0, sys.argv[1])
from config import Config

config = Config()
assert config.source_commit == 'ea1623ed98d4b08d25b0154c54e5d81e3a126cdc'
assert config.source_tag == '0.1.3'
assert config.source_version == '0.1.0.dev0'
assert config.triton_commit == '7c56a5e40f7fd928dfd5c72902d5def0097db73a'
assert config.base_image_digest.endswith(
    'sha256:d1c08bf30382f6d8f49e0ad7130ceb4e3a31484ce4bdd3b1aeb7787b5d2fb14e'
)
assert config.base_image_compressed_bytes == 19_074_775_146
assert config.minimum_data_available_bytes == 220_000_000_000
PY

printf '[3/4] zero-device build recipe\n'
python3 - "$SCRIPT_DIR" <<'PY'
import sys

sys.path.insert(0, sys.argv[1])
from config import Config
import build_plan

config = Config()
dockerfile = build_plan.dockerfile(config)
plan = build_plan.plan_value(config)
dockerd = build_plan.isolated_dockerd_command(config)
build = build_plan.build_command(config)
assert dockerfile.startswith(f'FROM {config.base_image_digest}\n')
assert f'PYTORCH_ROCM_ARCH=gfx906' in dockerfile
assert config.triton_commit in dockerfile
assert 'ENTRYPOINT []' in dockerfile
assert plan['device_mappings'] == []
assert '--device' not in dockerfile
assert '/dev/kfd' not in dockerfile
assert '/dev/dri' not in dockerfile
assert all('--device' not in item for item in build)
assert f'--data-root={config.remote_docker_data}' in dockerd
assert '--bridge=none' in dockerd
assert '--iptables=false' in dockerd
assert '--network=host' in build
assert f'--memory={config.build_memory_bytes}' in build
PY

printf '[4/4] generated remote inventory syntax\n'
python3 - "$SCRIPT_DIR" <<'PY'
import subprocess
import sys

sys.path.insert(0, sys.argv[1])
from config import Config
import preflight

script = preflight.remote_script(Config())
assert '/opt/hyhal' not in script
assert 'hy-smi' not in script
assert 'accelerator_gate=not-required-build-has-zero-device-mappings' in script
assert 'torch_wheel_bytes=' in script
assert 'vendor_triton_wheel_bytes=' in script
result = subprocess.run(
    ['bash', '-n'],
    input=script,
    stdout=subprocess.PIPE,
    stderr=subprocess.PIPE,
    text=True,
    check=False,
)
assert result.returncode == 0, result.stderr
PY

printf 'z100l_source_build_self_test=PASS\n'
