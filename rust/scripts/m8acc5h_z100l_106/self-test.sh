#!/usr/bin/env bash
set -o errexit -o nounset -o pipefail

umask 077

readonly SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
readonly REPO_ROOT="$(cd "$SCRIPT_DIR/../../.." && pwd -P)"
# shellcheck disable=SC1091
source "$REPO_ROOT/hack/lib/init.sh"

printf '[1/5] Python and shell syntax\n'
python3 - "$SCRIPT_DIR" <<'PY'
import sys
from pathlib import Path

for path in Path(sys.argv[1]).glob('*.py'):
    compile(path.read_text(encoding='utf-8'), str(path), 'exec')
PY
for script in "$SCRIPT_DIR"/*.sh; do
  bash -n "$script"
done

printf '[2/5] frozen configuration and no-side-effect plan\n'
python3 - "$SCRIPT_DIR" <<'PY'
import sys
from pathlib import PurePosixPath

sys.path.insert(0, sys.argv[1])
from config import Config
import runtime_tool
import support

config = Config()
plan = runtime_tool.plan_value(config)
manifest = support.parse_manifest(config.model_manifest)
assert len(manifest) == config.model_file_count
assert config.base_image_id.startswith('sha256:')
assert config.base_image_digest.endswith(
    'sha256:42450e69ac1b74c48b10f1990b762b2823a85cb36590a96b27cdc6387c0bc212'
)
assert config.triton_wheel_sha256 == '0b8d62adcb5e8513befa0a0381effebc13fd98e340009ea524f7ee9c77909de0'
assert config.sitecustomize_sha256 == '8742a84469e4baa55e43e8aed5686170b186f1a8cb65b987ed66ebb949904014'
assert config.remote_cache.parent == PurePosixPath(
    '/data/gpustack-rust-worker/image-cache'
)
assert config.remote_root not in config.remote_docker_data.parents
assert config.ssh_command()[-3:] == [config.hygon_host, 'bash', '-s']
assert plan['devices'] == [str(path) for path in config.device_paths]
assert plan['denied_devices'] == [str(path) for path in config.denied_device_paths]
assert plan['phases'][-1] == 'exact-cleanup-and-post-audit'
PY

printf '[3/5] authorization and evidence binding\n'
python3 - "$SCRIPT_DIR" <<'PY'
import json
import os
import sys
import tempfile
from pathlib import Path

sys.path.insert(0, sys.argv[1])
from config import Config
import support

config = Config()
if os.name == 'nt':
    support.private_file = lambda path: None
with tempfile.TemporaryDirectory() as directory:
    root = Path(directory)
    authorization = root / 'authorization.json'
    authorization.write_text(
        json.dumps(
            {
                'stage': config.authorization_stage,
                'approved': True,
                'expected_head': '1' * 40,
                'preflight_manifest_sha256': '2' * 64,
                'nonce': 'offline-self-test',
            }
        ),
        encoding='utf-8',
    )
    authorization.chmod(0o600)
    support.validate_authorization(
        authorization, '1' * 40, '2' * 64, config.authorization_stage
    )
    evidence = support.Evidence(root / 'evidence')
    evidence.text('result.txt', 'status=PASS\n')
    manifest_sha = evidence.seal()
    support.verify_manifest(evidence.path, manifest_sha)
PY

printf '[4/5] container isolation and cleanup contract\n'
python3 - "$SCRIPT_DIR" <<'PY'
import inspect
import sys

sys.path.insert(0, sys.argv[1])
from config import Config
import runtime_tool

config = Config()
metadata = runtime_tool.common_container_args(
    config, 'metadata', 'none', devices=False
)
accelerated = runtime_tool.common_container_args(
    config, 'accelerated', 'none', devices=True
)
vllm = runtime_tool.common_container_args(
    config, 'vllm', 'host', devices=True, model=True
)
assert '--privileged' not in metadata + accelerated + vllm
assert '--device' not in metadata
for path in config.device_paths:
    assert f'{path}:{path}:rwm' in accelerated
for path in config.denied_device_paths:
    assert str(path) in runtime_tool.device_contract(config)
assert 'none' in metadata
assert 'host' in vllm
assert f'type=bind,src={config.model_path},dst=/models/qwen25,readonly' in vllm
source = inspect.getsource(runtime_tool)
assert 'docker image save' in source
assert 'docker pull' not in source
assert "['umount', '--', str(namespace_mount)]" in source
assert '--force' not in source[source.index("['umount'"):]
assert '--lazy' not in source
PY

printf '[5/5] inference response semantics\n'
python3 - "$SCRIPT_DIR" <<'PY'
import sys

sys.path.insert(0, sys.argv[1])
import inference_probe

calls = []


def fake_request(url, body=None):
    calls.append((url, body))
    if url.endswith('/v1/models'):
        return 200, {'data': [{'id': 'd368-qwen25-05b'}]}
    return 200, {'choices': [{'text': ' B'}]}


inference_probe.request_json = fake_request
sys.argv = [
    'inference_probe.py',
    '--base-url',
    'http://127.0.0.1:23150',
    '--model',
    'd368-qwen25-05b',
]
inference_probe.main()
assert len(calls) == 4
PY

printf 'z100l_d368_self_test=PASS\n'
