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
from pathlib import Path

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
assert config.runner_image == (
    'sha256:6753bb55fa3528bd68a783c0c636a5c2ad62671b89c596c57af578a9ec420df0'
)
assert config.runner_tag == (
    'gpustack/z100l-vllm:gfx906-ea1623ed-numpy1-segstride1'
)
assert config.runner_size_bytes == 87_540_465_213
assert config.runner_artifact_manifest_sha256 == (
    '8e2fd87b0da05c9b5efef89dca713d9e7cb4cdd9a8323cd9082f39436e6c9ba9'
)
assert config.ssh_command()[-3:] == [config.hygon_host, 'bash', '-s']
assert f'ControlPath={config.ssh_control_path}' in config.ssh_command()
assert 'ControlMaster=no' in config.ssh_command()
assert {'-M', '-N', '-f'}.issubset(config.ssh_master_start_command())
assert config.ssh_master_start_command()[-1] == config.hygon_host
assert config.hygon_host == 'root@192.168.10.15'
assert config.worker_ip == '192.168.10.15'
assert config.worker_ifname == 'enp1s0'
assert config.cluster_name == 'm8acc5h-z100l-cluster-a6'
assert config.worker_name == 'm8acc5h-z100l-worker-a6'
assert config.model_name == 'm8acc5h-z100l-qwen25-05b-a6'
assert config.remote_root == Path(
    '/data/gpustack-rust-worker/m8acc5h-z100l-segstride1-managed-a6'
)
assert config.remote_run_root == Path('/run/gs-z1-mgd-a6')
assert len(
    str(config.remote_docker_exec / 'containerd/containerd-debug.sock').encode(
        'utf-8'
    )
) < 104
assert config.authorization_stage.endswith('segstride1-managed-vllm-window')
assert config.remote_docker_data.parent == config.remote_docker_cache
assert config.remote_docker_cache.parent == Path('/data/gpustack-rust-worker/image-cache')
assert config.remote_root not in config.remote_docker_data.parents
assert config.remote_server_url == 'http://127.0.0.1:28091/'
assert "stat -c '%F" not in (config.proxy_script.parent / 'preflight.py').read_text(
    encoding='utf-8'
)
assert 'ExitOnForwardFailure=yes' in config.ssh_master_start_command()
assert 'StreamLocalBindUnlink=no' in config.ssh_master_start_command()
assert config.server_url == 'http://127.0.0.1:18091/'
assert f'{config.remote_server_socket}:127.0.0.1:18091' in config.ssh_master_start_command()
assert config.api_key_file.name == 'm8acc5h-management-api-key'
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
import json
import subprocess
import inspect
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

worker_start_scripts = {}


def fake_remote_json(config, evidence, name, script, timeout=120):
    worker_start_scripts[name] = script
    return {'pid': 1, 'health': 200, 'ready': 200, 'metrics': 200}


original_remote_json = runtime_tool.remote_json
runtime_tool.remote_json = fake_remote_json
try:
    runtime_tool.start_worker(config, FakeEvidence())
finally:
    runtime_tool.remote_json = original_remote_json
worker_start = worker_start_scripts['worker-start']
assert f'http://{config.worker_ip}:{config.worker_port}/healthz' in worker_start
assert f'http://{config.worker_ip}:{config.worker_port}/readyz' in worker_start
assert f'http://{config.worker_ip}:{config.metrics_port}/metrics' in worker_start
assert f'http://127.0.0.1:{config.worker_port}/healthz' not in worker_start

observed_worker = {
    'cluster_id': 7,
    'ip': config.worker_ip,
    'ifname': config.worker_ifname,
    'port': config.worker_port,
    'metrics_port': config.metrics_port,
    'state': 'ready',
    'labels': {'implementation': 'rust'},
    'status': {
        'gpu_devices': [
            {
                'type': config.accelerator_backend,
                'index': config.accelerator_index,
                'uuid': config.accelerator_stable_id,
                'compute_capability': 'gfx916',
            }
        ]
    },
}
original_wait_named_item = runtime_tool.wait_named_item
runtime_tool.wait_named_item = lambda *_args: observed_worker
worker_evidence = FakeEvidence()
try:
    runtime_tool.validate_worker(config, worker_evidence, 7)
except runtime_tool.support.GateError as error:
    assert str(error) == "Worker reported graphics version 'gfx916'; expected gfx906"
else:
    raise SystemExit('Worker validation accepted an unexpected graphics version')
finally:
    runtime_tool.wait_named_item = original_wait_named_item
assert stability_summary['worker-observed.json'] == observed_worker

managed_manifest = {
    'schema_version': 1,
    'instance_id': 127,
    'worker_uuid': 'worker-uuid',
    'spec': {
        'schema_version': 3,
        'mode': 'managed',
        'deployment_id': '127',
        'accelerator_backend': config.accelerator_backend,
        'gpus': [
            {'uuid': config.accelerator_stable_id, 'host_index': 0},
        ],
        'resolved_image_digest': config.runner_image,
    },
}
runtime_tool.validate_managed_manifest(config, managed_manifest, 127, 'worker-uuid')
try:
    runtime_tool.validate_managed_manifest(
        config,
        {
            'schema_version': 3,
            'instance_id': 127,
            'worker_uuid': 'worker-uuid',
            'accelerator_backend': config.accelerator_backend,
            'gpus': managed_manifest['spec']['gpus'],
            'resolved_image_digest': config.runner_image,
        },
        127,
        'worker-uuid',
    )
except runtime_tool.support.GateError:
    pass
else:
    raise SystemExit('flattened Managed manifest was accepted')

assert runtime_tool.NATURAL_CHAT_CASES == (
    ('arithmetic', 'What is 2 + 2? Reply with only the number.', '4'),
    (
        'capital',
        'What is the capital of France? Reply with only the city name.',
        'Paris',
    ),
)


class FakeChatResponse:
    status = 200

    def __enter__(self):
        return self

    def __exit__(self, _kind, _value, _traceback):
        return False

    def read(self, _limit):
        return b'{"choices":[{"message":{"content":"4"}}]}'


captured_chat = {}
original_urlopen = runtime_tool.urllib.request.urlopen


def fake_urlopen(request, timeout):
    captured_chat['body'] = json.loads(request.data)
    captured_chat['destination'] = request.get_header('X-gpustack-model-instance')
    captured_chat['timeout'] = timeout
    return FakeChatResponse()


runtime_tool.urllib.request.urlopen = fake_urlopen
try:
    code, response = runtime_tool.chat_request(
        'https://example.invalid/v1/chat/completions',
        'secret-token',
        config.model_name,
        runtime_tool.NATURAL_CHAT_CASES[0][1],
        'model-41-73.static',
    )
finally:
    runtime_tool.urllib.request.urlopen = original_urlopen
assert code == 200
assert response['choices'][0]['message']['content'] == '4'
assert captured_chat == {
    'body': {
        'model': config.model_name,
        'messages': [
            {'role': 'user', 'content': runtime_tool.NATURAL_CHAT_CASES[0][1]}
        ],
        'temperature': 0,
        'max_tokens': 16,
        'seed': 368,
    },
    'destination': 'model-41-73.static',
    'timeout': 180,
}

for _case_id, _prompt, expected_content in runtime_tool.NATURAL_CHAT_CASES:
    valid_chat = {
        'choices': [
            {'message': {'role': 'assistant', 'content': f' {expected_content}\n'}},
        ]
    }
    runtime_tool.validate_chat(valid_chat, expected_content)
    for invalid_content in ('', f'{expected_content} extra', 'unrelated output'):
        invalid_chat = {
            'choices': [
                {'message': {'role': 'assistant', 'content': invalid_content}},
            ]
        }
        try:
            runtime_tool.validate_chat(invalid_chat, expected_content)
        except runtime_tool.support.GateError:
            pass
        else:
            raise SystemExit('natural semantic chat mismatch was accepted')

listener_namespace = {}
exec(runtime_tool.support.UNIX_LISTENER_COUNTER, listener_namespace)
count_unix_listeners = listener_namespace['count_unix_listeners']
socket_path = '/run/gpustack-m8acc5h-server-forward.sock'
unix_entries = [
    f'000: 00000002 00000000 00010000 0001 01 1 {socket_path}',
    f'001: 00000003 00000000 00000000 0001 03 2 {socket_path}',
    '002: 00000002 00000000 00010000 0001 01 3 /run/foreign.sock',
]
assert count_unix_listeners(unix_entries, socket_path) == 1
preflight_source = (config.proxy_script.parent / 'preflight.py').read_text(
    encoding='utf-8'
)
assert '{support.UNIX_LISTENER_COUNTER}' in preflight_source
assert "print(f'server_socket_listeners={{listeners}}')" in preflight_source
assert 'server_socket_listeners={active}' not in preflight_source


class CleanupEvidence:
    def __init__(self):
        self.values = {}

    def json(self, name, value):
        self.values[name] = value


cleanup_worker = {
    'id': 423,
    'name': config.worker_name,
    'cluster_id': 7,
    'hostname': config.hygon_hostname,
    'ip': config.worker_ip,
    'ifname': config.worker_ifname,
    'port': config.worker_port,
    'metrics_port': config.metrics_port,
    'labels': {'implementation': 'rust'},
}
original_named_item = runtime_tool.named_item
runtime_tool.named_item = lambda _config, resource, name: (
    cleanup_worker if resource == 'workers' and name == config.worker_name else None
)
cleanup_evidence = CleanupEvidence()
try:
    recovered_id = runtime_tool.resolve_cleanup_worker_id(
        config, {'cluster_id': 7}, cleanup_evidence
    )
finally:
    runtime_tool.named_item = original_named_item
assert recovered_id == 423
assert cleanup_evidence.values['worker-recovered-for-cleanup.json'] == cleanup_worker
conflicting_worker = dict(cleanup_worker, cluster_id=8)
runtime_tool.named_item = lambda _config, resource, name: (
    conflicting_worker if resource == 'workers' and name == config.worker_name else None
)
try:
    runtime_tool.resolve_cleanup_worker_id(config, {'cluster_id': 7}, CleanupEvidence())
except runtime_tool.support.GateError:
    pass
else:
    raise SystemExit('cleanup accepted a Worker from another Cluster')
finally:
    runtime_tool.named_item = original_named_item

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
cleanup_source = inspect.getsource(runtime_tool.cleanup)
assert cleanup_source.index('capture_remote_runtime_diagnostics') < cleanup_source.index(
    "failed_step = 'delete_model'"
)
assert cleanup_source.index('stop_remote_runtime') < cleanup_source.index(
    "failed_step = 'delete_model'"
)
runner_source = inspect.getsource(runtime_tool.verify_runner)
assert 'runner_cache=verified-local-only' in runner_source
assert 'docker' in runner_source and 'pull' not in runner_source
model_source = inspect.getsource(runtime_tool.create_model)
assert "'--dtype=bfloat16'" in model_source
container_source = inspect.getsource(runtime_tool.validate_container)
assert "'VLLM_ROCM_USE_SKINNY_GEMM=0'" in container_source
assert "'VLLM_DCU_BF16=1'" in container_source
assert 'VLLM_GFX906_ATTN_EAGER_FALLBACK=' in container_source
inference_source = inspect.getsource(runtime_tool.inference_gates)
assert 'NATURAL_CHAT_CASES' in inference_source
assert 'worker-direct-chat-' in inference_source
assert 'repeated-chat-' in inference_source
remove_source = inspect.getsource(runtime_tool.remove_remote_trees)
assert "['umount', '--', str(namespace_mount)]" in remove_source
assert "parts[separator + 1] != 'nsfs'" in remove_source
assert 'unexpected mount' in remove_source
assert remove_source.index("['umount', '--'") < remove_source.index(
    'shutil.rmtree(target)'
)
assert 'umount -l' not in remove_source
assert 'umount -f' not in remove_source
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
grep -q "M8-ACC.5H-Z100L-numpy1-segstride1-managed-read-only-preflight" "$SCRIPT_DIR/preflight.py"
grep -q "M8-ACC.5H-Z100L-numpy1-segstride1-managed-vllm-window" "$SCRIPT_DIR/config.py"
grep -q "M8ACC5H_AUTHORIZATION" "$SCRIPT_DIR/executor.sh"
grep -q "M8ACC5H_WATCHDOG_CLEANUP_EVIDENCE" "$SCRIPT_DIR/watchdog.sh"
printf 'm8acc5h_106_formal_tool_self_test=PASS\n'
