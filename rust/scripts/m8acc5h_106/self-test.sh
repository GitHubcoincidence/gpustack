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

printf '[2/5] frozen configuration and model fixtures\n'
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
assert f'ControlPath={config.ssh_control_path}' in config.ssh_command()
assert 'ControlMaster=no' in config.ssh_command()
assert {'-M', '-N', '-f'}.issubset(config.ssh_master_start_command())
assert config.ssh_master_start_command()[-1] == config.hygon_host
assert config.hygon_host == 'root@192.168.10.15'
assert config.worker_ip == '192.168.10.15'
assert config.worker_ifname == 'enp1s0'
assert config.cluster_name == 'm8acc5h-dtk-cluster-a2'
assert config.remote_server_url == 'http://127.0.0.1:28091/'
assert "stat -c '%F" not in (config.proxy_script.parent / 'preflight.py').read_text(
    encoding='utf-8'
)
assert 'ExitOnForwardFailure=yes' in config.ssh_master_start_command()
assert 'StreamLocalBindUnlink=no' in config.ssh_master_start_command()
assert f'{config.remote_server_socket}:127.0.0.1:18091' in config.ssh_master_start_command()
assert config.ssh_direct_command()[-3:] == [config.hygon_host, 'bash', '-s']
assert 'ControlPath=none' in config.ssh_direct_command()
assert config.ssh_master_command('check')[-2:] == [
    'check',
    config.hygon_host,
]
assert config.ssh_master_attempts == 5
assert config.ssh_stability_samples == 5
assert config.ssh_stability_interval == 30
assert config.binary.name == 'gpustack-rs'
assert config.binary.parent.name == 'release'
assert config.binary_copy_timeout == 600
assert '-C' in config.scp_command(config.binary, config.remote_binary_partial)
assert config.scp_command(config.binary, config.remote_binary_partial)[-2:] == [
    str(config.binary),
    f'{config.hygon_host}:{config.remote_binary_partial}',
]
PY

printf '[3/5] exact authorization and evidence binding\n'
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
    evidence = support.Evidence(Path(directory) / 'evidence')
    evidence.text('result.txt', 'status=PASS\n')
    manifest_sha = evidence.seal()
    support.verify_manifest(evidence.path, manifest_sha)
PY

printf '[4/5] lifecycle and parser contract\n'
python3 - "$SCRIPT_DIR" <<'PY'
import subprocess
import sys

sys.path.insert(0, sys.argv[1])
import runtime_tool

runtime_tool.require_state_sequence(
    ['pending', 'scheduled', 'initializing', 'starting', 'running']
)
try:
    runtime_tool.require_state_sequence(['pending', 'starting', 'running'])
except runtime_tool.support.GateError:
    pass
else:
    raise SystemExit('incomplete lifecycle was accepted')
help_text = runtime_tool.build_parser().format_help()
for command in ('execute', 'cleanup', 'post-audit'):
    assert command in help_text

config = runtime_tool.Config()
config.ssh_stability_samples = 3
config.ssh_stability_interval = 0
stability_calls = []
stability_summary = {}


class FakeEvidence:
    def json(self, name, value):
        stability_summary[name] = value


def fake_evidence_remote(config, evidence, name, script, timeout, check=True):
    stability_calls.append(name)
    return subprocess.CompletedProcess(
        [],
        0,
        (
            f'hostname={config.hygon_hostname}\n'
            'server_health=200\n'
            'server_tcp_listeners=0\n'
        ),
        '',
    )


original_evidence_remote = runtime_tool.evidence_remote
runtime_tool.evidence_remote = fake_evidence_remote
try:
    runtime_tool.require_stable_remote_session(config, FakeEvidence())
finally:
    runtime_tool.evidence_remote = original_evidence_remote
assert stability_calls == ['ssh-stability-1', 'ssh-stability-2', 'ssh-stability-3']
assert stability_summary['ssh-stability-summary.json'] == {
    'interval_seconds': 0,
    'samples': 3,
    'window_seconds': 0,
}

snapshot_a = '''[containers]
{"ID":"container-a","Mounts":"/data,/opt","Labels":"z=1,a=2"}
[images]
{"ID":"sha256:image-a","Repository":"example.invalid/runner"}
'''
snapshot_b = '''[containers]
{"Labels":"a=2,z=1","Mounts":"/opt,/data","ID":"container-a"}
[images]
{"Repository":"example.invalid/runner","ID":"sha256:image-a"}
'''
assert runtime_tool.support.canonicalize_docker_snapshot(
    snapshot_a
) == runtime_tool.support.canonicalize_docker_snapshot(snapshot_b)
PY

python3 - "$SCRIPT_DIR" <<'PY'
import os
import socket
import subprocess
import sys
import tempfile
import threading
import time
from pathlib import Path

script_dir = Path(sys.argv[1])
with tempfile.TemporaryDirectory() as directory:
    unix_path = Path(directory) / 'upstream.sock'
    upstream = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    upstream.bind(str(unix_path))
    unix_path.chmod(0o600)
    upstream.listen(1)
    reservation = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
    reservation.bind(('127.0.0.1', 0))
    port = reservation.getsockname()[1]
    reservation.close()

    def echo_once():
        connection, _address = upstream.accept()
        chunks = []
        while True:
            chunk = connection.recv(1024)
            if not chunk:
                break
            chunks.append(chunk)
        connection.sendall(b''.join(chunks).upper())
        connection.close()

    echo = threading.Thread(target=echo_once, daemon=True)
    echo.start()
    proxy = subprocess.Popen(
        [
            sys.executable,
            str(script_dir / 'loopback_proxy.py'),
            '--listen-port',
            str(port),
            '--unix-socket',
            str(unix_path),
        ],
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
    )
    client = None
    try:
        for _ in range(50):
            try:
                client = socket.create_connection(('127.0.0.1', port), timeout=1)
                break
            except OSError:
                time.sleep(0.1)
        assert client is not None
        listeners = []
        with open('/proc/net/tcp', encoding='utf-8') as stream:
            next(stream)
            for line in stream:
                fields = line.split()
                address, port_hex = fields[1].split(':')
                if int(port_hex, 16) == port and fields[3] == '0A':
                    listeners.append(address)
        assert listeners == ['0100007F']
        client.sendall(b'gpustack')
        client.shutdown(socket.SHUT_WR)
        response = b''
        while True:
            chunk = client.recv(1024)
            if not chunk:
                break
            response += chunk
        assert response == b'GPUSTACK'
        echo.join(timeout=5)
        assert not echo.is_alive()
    finally:
        if client is not None:
            client.close()
        proxy.terminate()
        proxy.wait(timeout=5)
        upstream.close()
    assert proxy.returncode == 0
    assert proxy.stdout.read() == ''
    assert proxy.stderr.read() == ''
PY

printf '[5/5] static safety boundary\n'
if grep -REn --exclude='self-test.sh' -- \
  'docker system prune|docker volume prune|--privileged|rm -rf|StrictHostKeyChecking=no' \
  "$SCRIPT_DIR"; then
  printf 'STOP: tool contains a forbidden broad operation\n' >&2
  exit 1
fi
grep -q "BatchMode=yes" "$SCRIPT_DIR/config.py"
grep -q "IdentitiesOnly=yes" "$SCRIPT_DIR/config.py"
grep -q "ConnectionAttempts=1" "$SCRIPT_DIR/config.py"
grep -q "ControlMaster=yes" "$SCRIPT_DIR/config.py"
grep -q "ssh_stability_samples = 5" "$SCRIPT_DIR/config.py"
grep -q "M8-ACC.5H-read-only-preflight" "$SCRIPT_DIR/preflight.py"
grep -q "M8-ACC.5H-hygon-managed-vllm-window" "$SCRIPT_DIR/config.py"
grep -q "M8ACC5H_AUTHORIZATION" "$SCRIPT_DIR/executor.sh"
grep -q "M8ACC5H_WATCHDOG_CLEANUP_EVIDENCE" "$SCRIPT_DIR/watchdog.sh"
printf 'm8acc5h_106_formal_tool_self_test=PASS\n'
