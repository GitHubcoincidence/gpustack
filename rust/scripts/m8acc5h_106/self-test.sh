#!/usr/bin/env bash
set -o errexit -o nounset -o pipefail

umask 077

readonly SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
readonly REPO_ROOT="$(cd "$SCRIPT_DIR/../../.." && pwd -P)"
# shellcheck disable=SC1091
source "$REPO_ROOT/hack/lib/init.sh"

printf '[1/4] Python syntax\n'
python3 - "$SCRIPT_DIR" <<'PY'
import sys
from pathlib import Path

for path in Path(sys.argv[1]).glob('*.py'):
    compile(path.read_text(encoding='utf-8'), str(path), 'exec')
PY

printf '[2/4] frozen configuration and model fixtures\n'
python3 - "$SCRIPT_DIR" <<'PY'
import json
import sys

sys.path.insert(0, sys.argv[1])
from config import Config
import support

config = Config()
manifest = support.parse_manifest(config.model_manifest)
metadata = json.loads(config.model_metadata.read_text(encoding='utf-8'))
assert len(manifest) == config.model_file_count
assert manifest['model.safetensors'] == config.model_weight_sha256
assert metadata['total_bytes'] == config.model_total_bytes
assert metadata['weight_sha256'] == config.model_weight_sha256
assert config.runner_image.endswith(config.runner_digest)
assert config.ssh_command()[-3:] == [config.hygon_host, 'bash', '-s']
PY

printf '[3/4] exact authorization binding\n'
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
with tempfile.TemporaryDirectory() as directory:
    path = Path(directory) / 'authorization.json'
    value = {
        'stage': config.authorization_stage,
        'approved': True,
        'expected_head': '1' * 40,
        'preflight_manifest_sha256': '2' * 64,
        'nonce': 'offline-self-test',
    }
    path.write_text(json.dumps(value), encoding='utf-8')
    path.chmod(0o600)
    support.validate_authorization(path, '1' * 40, '2' * 64, config.authorization_stage)
    try:
        support.validate_authorization(path, '3' * 40, '2' * 64, config.authorization_stage)
    except support.GateError:
        pass
    else:
        raise SystemExit('authorization accepted the wrong HEAD')
PY

printf '[4/4] static safety boundary\n'
if grep -REn --exclude='self-test.sh' -- \
  'docker system prune|docker volume prune|--privileged|rm -rf|StrictHostKeyChecking=no' \
  "$SCRIPT_DIR"; then
  printf 'STOP: tool contains a forbidden broad operation\n' >&2
  exit 1
fi
grep -q "BatchMode=yes" "$SCRIPT_DIR/config.py"
grep -q "IdentitiesOnly=yes" "$SCRIPT_DIR/config.py"
grep -q "ConnectionAttempts=3" "$SCRIPT_DIR/config.py"
grep -q "M8-ACC.5H-read-only-preflight" "$SCRIPT_DIR/preflight.py"
printf 'm8acc5h_106_preflight_self_test=PASS\n'
