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
from pathlib import Path, PurePosixPath

sys.path.insert(0, sys.argv[1])
from attention_kernel_config import AttentionKernelConfig
from attention_kernel_overlay_config import AttentionKernelOverlayConfig
from config import Config
from cpu_reference_config import CpuReferenceConfig
from differential_config import DifferentialConfig
from eager_fallback_config import EagerFallbackConfig
from segment_stride_semantic_config import SegmentStrideSemanticConfig
import attention_kernel_probe
import attention_kernel_tool
import cpu_reference_probe
import cpu_reference_tool
import differential_tool
import eager_fallback_tool
import natural_prompt_probe
import preflight
import runtime_tool
import segment_stride_semantic_tool
import support

config = Config()
attention_config = AttentionKernelConfig()
attention_overlay_config = AttentionKernelOverlayConfig()
cpu_config = CpuReferenceConfig()
diff_config = DifferentialConfig()
eager_config = EagerFallbackConfig()
semantic_config = SegmentStrideSemanticConfig()
plan = runtime_tool.plan_value(config)
attention_plan = attention_kernel_tool.plan_value(attention_config)
attention_overlay_plan = attention_kernel_tool.plan_value(attention_overlay_config)
cpu_plan = cpu_reference_tool.plan_value(cpu_config)
diff_plan = differential_tool.plan_value(diff_config)
eager_plan = eager_fallback_tool.plan_value(eager_config)
semantic_plan = eager_fallback_tool.plan_value(semantic_config)
manifest = support.parse_manifest(config.model_manifest)
assert len(manifest) == config.model_file_count
assert config.image_id == (
    'sha256:dd361e36a4744a1804ee78341fd3a77446cf8f1b28f4959352f4b4581147dbe2'
)
assert config.image_size_bytes == 87_540_247_473
assert config.artifact_manifest_sha256 == (
    '9993d83464f63f3a4f9f1311edf58057476d1995039d57326ec8080977226c0c'
)
assert config.remote_cache.parent == PurePosixPath(
    '/data/gpustack-rust-worker/image-cache'
)
assert config.remote_root not in config.remote_docker_data.parents
assert config.ssh_command()[-3:] == [config.hygon_host, 'bash', '-s']
assert plan['devices'] == [str(path) for path in config.device_paths]
assert plan['denied_devices'] == [str(path) for path in config.denied_device_paths]
assert plan['phases'][-1] == 'exact-cleanup-and-post-audit'
assert plan['candidate_image']['id'] == config.image_id
assert plan['candidate_image']['source'] == (
    'verified persistent isolated Docker cache'
)
assert plan['vllm_environment'] == {
    'VLLM_DCU_BF16': '1',
    'VLLM_ROCM_USE_SKINNY_GEMM': '0',
}
assert config.preflight_stage.endswith('numpy1-bf16-semantic-diagnostic-preflight')
assert config.authorization_stage.endswith('numpy1-bf16-semantic-diagnostic-window')
assert config.result_stage.endswith('numpy1-bf16-semantic-diagnostic')
assert cpu_config.preflight_stage.endswith('numpy1-cpu-reference-preflight')
assert cpu_config.authorization_stage.endswith('numpy1-cpu-reference-window')
assert cpu_config.result_stage.endswith('numpy1-cpu-reference')
assert cpu_plan['devices'] == []
assert cpu_plan['network'] == 'none'
assert '--device' not in cpu_plan['container_arguments']
assert f'type=bind,src={cpu_config.model_path},dst=/models/qwen25,readonly' in (
    cpu_plan['container_arguments']
)
assert diff_config.vllm_port == 23264
assert diff_config.preflight_stage.endswith('natural-differential-preflight')
assert diff_config.authorization_stage.endswith('natural-differential-window')
assert diff_config.result_stage.endswith('natural-differential')
assert diff_plan['phases'] == [
    'cpu-fp32-transformers-baseline',
    'single-dcu-bf16-transformers-comparison',
    'single-dcu-bf16-vllm-comparison',
    'exact-cleanup-and-post-audit',
]
assert '--device' not in diff_plan['cpu_arguments']
for path in diff_config.device_paths:
    assert f'{path}:{path}:rwm' in diff_plan['dcu_arguments']
assert eager_config.vllm_port == 23265
assert eager_config.preflight_stage.endswith('eager-attention-preflight')
assert eager_config.authorization_stage.endswith('eager-attention-window')
assert eager_config.result_stage.endswith('eager-attention')
assert eager_plan['vllm_environment'] == {
    'VLLM_DCU_BF16': '1',
    'VLLM_GFX906_ATTN_EAGER_FALLBACK': '1',
    'VLLM_ROCM_USE_SKINNY_GEMM': '0',
}
assert set(eager_config.vllm_environment) - set(config.vllm_environment) == {
    'VLLM_GFX906_ATTN_EAGER_FALLBACK'
}
assert eager_plan['image_id'] == config.image_id
assert eager_plan['model_path'] == str(config.model_path)
for path in eager_config.device_paths:
    assert f'{path}:{path}:rwm' in eager_plan['container_arguments']
assert attention_config.preflight_stage.endswith('attention-kernel-preflight')
assert attention_config.authorization_stage.endswith('attention-kernel-window')
assert attention_config.result_stage.endswith('attention-kernel-differential')
assert attention_plan['image_id'] == config.image_id
assert attention_plan['network'] == 'none'
assert attention_plan['model_mount'] is False
assert attention_plan['server_resources'] is False
assert str(config.model_path) not in attention_plan['container_arguments']
assert attention_plan['matrix'] == {
    'block_size': 16,
    'decode_kv_lengths': [44, 128, 512, 2048],
    'dtypes': ['bfloat16', 'float16'],
    'head_size': 64,
    'kv_heads': 2,
    'prefill_query_length': 43,
    'query_heads': 14,
    'runs_per_case': 3,
    'seed': 20261211,
    'tolerances': {
        'bfloat16': {'atol': 0.03, 'rtol': 0.03},
        'float16': {'atol': 0.001, 'rtol': 0.001},
    },
}
assert attention_overlay_config.image_tag.endswith(
    'gfx906-ea1623ed-numpy1-segstride1'
)
assert attention_overlay_config.image_id == (
    'sha256:6753bb55fa3528bd68a783c0c636a5c2ad62671b89c596c57af578a9ec420df0'
)
assert attention_overlay_config.image_size_bytes == 87_540_465_213
assert attention_overlay_config.artifact_manifest_sha256 == (
    '8e2fd87b0da05c9b5efef89dca713d9e7cb4cdd9a8323cd9082f39436e6c9ba9'
)
assert attention_overlay_config.remote_root != attention_config.remote_root
assert attention_overlay_config.remote_run_root != attention_config.remote_run_root
containerd_debug_socket = (
    attention_overlay_config.remote_docker_exec
    / 'containerd/containerd-debug.sock'
)
assert len(str(containerd_debug_socket).encode('utf-8')) < 104
assert attention_overlay_config.owner_label != attention_config.owner_label
assert attention_overlay_config.owner_value != attention_config.owner_value
assert attention_overlay_config.preflight_stage.endswith(
    'numpy1-segstride1-attention-kernel-preflight'
)
assert attention_overlay_config.authorization_stage.endswith(
    'numpy1-segstride1-attention-kernel-window'
)
assert attention_overlay_config.result_stage.endswith(
    'numpy1-segstride1-attention-kernel-differential'
)
assert attention_overlay_plan['image_id'] == attention_overlay_config.image_id
assert attention_overlay_plan['matrix'] == attention_plan['matrix']
assert attention_overlay_plan['planned_cases'] == attention_plan['planned_cases']
assert attention_overlay_plan['network'] == 'none'
assert attention_overlay_plan['model_mount'] is False
assert attention_overlay_plan['server_resources'] is False
assert str(config.model_path) not in attention_overlay_plan['container_arguments']
assert semantic_config.image_id == attention_overlay_config.image_id
assert semantic_config.image_tag == attention_overlay_config.image_tag
assert semantic_config.artifact_manifest_sha256 == (
    attention_overlay_config.artifact_manifest_sha256
)
assert semantic_config.model_path == config.model_path
assert semantic_config.vllm_environment == config.vllm_environment
assert 'VLLM_GFX906_ATTN_EAGER_FALLBACK' not in semantic_config.vllm_environment
assert semantic_config.vllm_port == 23268
assert semantic_config.remote_root != attention_overlay_config.remote_root
assert semantic_config.remote_run_root != attention_overlay_config.remote_run_root
semantic_containerd_debug_socket = (
    semantic_config.remote_docker_exec / 'containerd/containerd-debug.sock'
)
assert len(str(semantic_containerd_debug_socket).encode('utf-8')) < 104
assert semantic_config.preflight_stage.endswith(
    'numpy1-segstride1-natural-semantic-preflight'
)
assert semantic_config.authorization_stage.endswith(
    'numpy1-segstride1-natural-semantic-window'
)
assert semantic_config.result_stage.endswith(
    'numpy1-segstride1-natural-semantic'
)
assert semantic_plan['image_id'] == attention_overlay_config.image_id
assert semantic_plan['model_path'] == str(config.model_path)
assert semantic_plan['vllm_environment'] == config.vllm_environment
for path in semantic_config.device_paths:
    assert f'{path}:{path}:rwm' in semantic_plan['container_arguments']
assert semantic_config.probe_files() == diff_config.probe_files()
script_directory = Path(sys.argv[1])
overlay_wrappers = {
    name: (script_directory / name).read_text(encoding='utf-8')
    for name in (
        'attention-kernel-overlay-cleanup.sh',
        'attention-kernel-overlay-executor.sh',
        'attention-kernel-overlay-post-audit.sh',
        'attention-kernel-overlay-preflight.sh',
        'attention-kernel-overlay-watchdog.sh',
    )
}
for wrapper in overlay_wrappers.values():
    assert 'attention_kernel_overlay_tool.py' in wrapper or (
        'attention-kernel-overlay-executor.sh' in wrapper
    )
    assert 'Z100L_ATTN_OVERLAY_' in wrapper
assert 'timeout --foreground --signal=TERM --kill-after=300 18000' in (
    overlay_wrappers['attention-kernel-overlay-watchdog.sh']
)
semantic_wrappers = {
    name: (script_directory / name).read_text(encoding='utf-8')
    for name in (
        'segment-stride-semantic-cleanup.sh',
        'segment-stride-semantic-executor.sh',
        'segment-stride-semantic-post-audit.sh',
        'segment-stride-semantic-preflight.sh',
        'segment-stride-semantic-watchdog.sh',
    )
}
for wrapper in semantic_wrappers.values():
    assert 'segment_stride_semantic_tool.py' in wrapper or (
        'segment-stride-semantic-executor.sh' in wrapper
    )
    assert 'Z100L_SEGSTRIDE_SEMANTIC_' in wrapper
assert 'timeout --foreground --signal=TERM --kill-after=300 14400' in (
    semantic_wrappers['segment-stride-semantic-watchdog.sh']
)
assert segment_stride_semantic_tool.SegmentStrideSemanticConfig is (
    SegmentStrideSemanticConfig
)
planned_attention = attention_kernel_probe.planned_cases()
assert len(planned_attention) == 18
assert planned_attention[0]['id'] == 'prefill-bfloat16-2d'
assert planned_attention[-1]['id'] == 'decode-float16-kv2048-one-segment'
fake_attention_record = {
    'cases': [
        {
            'case_id': case['id'],
            'deterministic': True,
            'runs': [{'within_tolerance': True}] * 3,
            'status': 'comparison',
        }
        for case in planned_attention
    ],
    'summary': {'planned_cases': len(planned_attention)},
}
attention_kernel_tool.validate_probe_record(fake_attention_record)
try:
    attention_kernel_tool.validate_probe_record(
        {**fake_attention_record, 'cases': fake_attention_record['cases'][:-1]}
    )
except support.GateError:
    pass
else:
    raise SystemExit('attention probe accepted an incomplete case matrix')
natural_prompt_probe.validate_cases(
    [
        {'id': 'arithmetic', 'content': '4'},
        {'id': 'capital', 'content': 'Paris'},
    ]
)
try:
    natural_prompt_probe.validate_cases(
        [
            {'id': 'arithmetic', 'content': '4'},
            {'id': 'capital', 'content': 'London'},
        ]
    )
except RuntimeError:
    pass
else:
    raise SystemExit('natural prompt probe accepted a wrong answer')
assert cpu_reference_probe.validate_content(' HYGON_OK\n') == 'HYGON_OK'
try:
    cpu_reference_probe.validate_content('unrelated')
except RuntimeError:
    pass
else:
    raise SystemExit('CPU reference accepted unrelated text')
for wrapper in Path(sys.argv[1]).glob('*.sh'):
    source = wrapper.read_text(encoding='utf-8')
    if wrapper.name != 'self-test.sh':
        assert 'Z100L_V085' not in source
        assert (
            'Z100L_SOURCE' in source
            or 'Z100L_CPU' in source
            or 'Z100L_DIFF' in source
            or 'Z100L_EAGER' in source
            or 'Z100L_ATTN' in source
            or 'Z100L_SEGSTRIDE_SEMANTIC' in source
        )
preflight_source = (Path(sys.argv[1]) / 'preflight.py').read_text(encoding='utf-8')
assert "stat -c '%F:%a:%u" not in preflight_source
assert 'docker manifest inspect' not in preflight_source
facts = {
    'hostname': config.hygon_hostname,
    'architecture': 'x86_64',
    'data_available_bytes': str(config.minimum_data_available_bytes),
    'artifact_metadata': '700:0:1',
    'artifact_manifest_sha256': config.artifact_manifest_sha256,
    'image_id': config.image_id,
    'image_architecture': 'amd64',
    'image_os': 'linux',
    'image_size_bytes': str(config.image_size_bytes),
    'image_tags': config.image_tag,
    'model_total_bytes': str(config.model_total_bytes),
    'model_file_count': str(config.model_file_count),
    'target_main_containers': '0',
    'target_processes': '0',
    'target_port_listeners': '0',
    'cache_dockerd_processes': '0',
    'cache_mounts': '0',
    'reserved_first': 'unused',
    'reserved_second': 'unused',
    'cache_state': 'present',
    'cache_metadata': '710:0:1',
    'cache_image_config_sha256': config.image_id.split(':', 1)[1],
    'device_contract': 'present',
}
for tool in (
    'bash',
    'curl',
    'docker',
    'dockerd',
    'find',
    'grep',
    'mountpoint',
    'python3',
    'readlink',
    'sha256sum',
    'ss',
    'stat',
    'umount',
):
    facts[f'tool_{tool}'] = 'present'
preflight.validate_remote_facts(config, facts)
facts['artifact_manifest_sha256'] = '0' * 64
try:
    preflight.validate_remote_facts(config, facts)
except support.GateError:
    pass
else:
    raise SystemExit('preflight accepted a drifted artifact manifest')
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
import subprocess
import sys
import tempfile
from pathlib import Path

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
assert 'VLLM_HCU_USE_CUSTOM_OPS=1' not in accelerated
for path in config.device_paths:
    assert f'{path}:{path}:rwm' in accelerated
for path in config.denied_device_paths:
    assert str(path) in runtime_tool.device_contract(config)
assert 'none' in metadata
assert 'host' in vllm
assert f'type=bind,src={config.model_path},dst=/models/qwen25,readonly' in vllm
source = inspect.getsource(runtime_tool)
assert 'image pull' not in source
assert 'docker manifest inspect' not in source
assert 'image load' not in source
assert 'gzip -cd' not in source
assert 'docker image save' not in source
assert "stat -c '%F:%a:%u'" not in source
assert "['umount', '--', str(namespace_mount)]" in source
assert '--force' not in source[source.index("['umount'"):]
assert '--lazy' not in source
execute_source = inspect.getsource(runtime_tool.execute)
assert execute_source.index('remote_pre_mutation_gate') < execute_source.index(
    "state['window_entered'] = True"
)
gate_source = inspect.getsource(runtime_tool.remote_pre_mutation_gate)
for invariant in (
    'for index in (0, 1)',
    'is not idle at window entry',
    'main Docker identity drifted',
    'pre-mutation-model-hashes',
    'model manifest drifted',
    'target_port_listeners',
):
    assert invariant in gate_source
vllm_source = inspect.getsource(runtime_tool.vllm_phase)
assert 'config.vllm_environment.items()' in vllm_source
assert "f'\\nexport {environment}'" in vllm_source

facts = (
    f'hostname={config.hygon_hostname}\n'
    'data_available_bytes=100000000000\n'
    'artifact_metadata=700:0:1\n'
    f'artifact_manifest_sha256={config.artifact_manifest_sha256}\n'
    f'model_total_bytes={config.model_total_bytes}\n'
    f'model_file_count={config.model_file_count}\n'
    'target_main_containers=0\n'
    'target_processes=0\n'
    'target_port_listeners=0\n'
    'cache_dockerd_processes=0\n'
    'cache_mounts=0\n'
    'cache_state=present\n'
    f'cache_image_config_sha256={config.image_id.split(":", 1)[1]}\n'
    'device_contract=present\n'
)
hy_smi = '0 Z100L 0% 0.0% Normal\n1 Z100L 0% 0.0% Normal\n'
docker_snapshot = '[containers]\n[images]\n'
model_hashes = 'a' * 64 + '  config.json\n'
original_evidence_remote = runtime_tool.evidence_remote
with tempfile.TemporaryDirectory() as directory:
    preflight = Path(directory)
    (preflight / 'main-docker-baseline.stdout').write_text(
        docker_snapshot, encoding='utf-8'
    )
    (preflight / 'model-hashes.stdout').write_text(
        model_hashes, encoding='utf-8'
    )
    drift_main_docker = [False]

    def fake_evidence_remote(config, evidence, name, script, timeout=60, check=True):
        if name == 'pre-mutation-facts':
            stdout = facts
        elif name == 'pre-mutation-hy-smi':
            stdout = hy_smi
        elif name == 'pre-mutation-main-docker':
            stdout = docker_snapshot + ('drift\n' if drift_main_docker[0] else '')
        else:
            assert name == 'pre-mutation-model-hashes'
            stdout = model_hashes
        return subprocess.CompletedProcess([], 0, stdout, '')

    runtime_tool.evidence_remote = fake_evidence_remote
    runtime_tool.remote_pre_mutation_gate(config, object(), preflight)
    drift_main_docker[0] = True
    try:
        runtime_tool.remote_pre_mutation_gate(config, object(), preflight)
    except runtime_tool.support.GateError:
        pass
    else:
        raise SystemExit('pre-mutation gate accepted main Docker drift')
runtime_tool.evidence_remote = original_evidence_remote

generated_scripts = {}


def capture_remote(config, evidence, name, script, timeout=60, check=True):
    generated_scripts[name] = script
    return subprocess.CompletedProcess([], 0, '', '')


runtime_tool.evidence_remote = capture_remote
runtime_tool.cleanup_remote(config, object(), 'cleanup-syntax')
runtime_tool.evidence_remote = original_evidence_remote
cleanup_script = generated_scripts['cleanup-syntax']
assert '\x00' not in cleanup_script
assert "tr '\\0' '\\n'" in cleanup_script
for expected in (
    'readlink -f "/proc/$pid/exe"',
    (
        f'if [ -S {config.remote_docker_socket} ] &&\n'
        f'  docker --host unix://{config.remote_docker_socket} info '
        '>/dev/null 2>&1; then'
    ),
    'stale_or_inactive_docker_socket=%s',
    f'--host=unix://{config.remote_docker_socket}',
    f'--data-root={config.remote_docker_data}',
    f'--exec-root={config.remote_docker_exec}',
    f'--pidfile={config.remote_docker_pid}',
):
    assert expected in cleanup_script
assert 'case "$command" in' not in cleanup_script
syntax = subprocess.run(
    ['bash', '-n'],
    input=cleanup_script,
    stdout=subprocess.PIPE,
    stderr=subprocess.PIPE,
    text=True,
    check=False,
)
assert syntax.returncode == 0, syntax.stderr
embedded_python = cleanup_script.split("python3 - <<'PY'\n", 1)[1].rsplit(
    '\nPY\n', 1
)[0]
compile(embedded_python, '<generated-cleanup>', 'exec')

rmsnorm_source = config.probe_files()[1].read_text(encoding='utf-8')
assert 'from vllm.config import VllmConfig, set_current_vllm_config' in rmsnorm_source
assert 'with set_current_vllm_config(VllmConfig()):' in rmsnorm_source
assert 'output = layer(value)' in rmsnorm_source
PY

printf '[5/5] inference response semantics\n'
python3 - "$SCRIPT_DIR" <<'PY'
import sys

sys.path.insert(0, sys.argv[1])
import differential_tool
import inference_probe
import natural_prompt_probe

calls = []


def fake_request(url, body=None):
    calls.append((url, body))
    if url.endswith('/v1/models'):
        return 200, {'data': [{'id': 'z100l-numpy1-bf16-qwen25-05b'}]}
    return 200, {
        'choices': [{'message': {'role': 'assistant', 'content': 'HYGON_OK'}}]
    }


inference_probe.request_json = fake_request
sys.argv = [
    'inference_probe.py',
    '--base-url',
    'http://127.0.0.1:23262',
    '--model',
    'z100l-numpy1-bf16-qwen25-05b',
]
inference_probe.main()
assert len(calls) == 4
assert all(
    call[1]['messages'][0]['content'] == 'Reply with exactly: HYGON_OK'
    for call in calls[1:]
)

inference_probe.request_json = lambda url, body=None: (
    (200, {'data': [{'id': 'z100l-numpy1-bf16-qwen25-05b'}]})
    if url.endswith('/v1/models')
    else (200, {'choices': [{'message': {'content': 'not the marker'}}]})
)
try:
    inference_probe.main()
except RuntimeError as error:
    assert 'content mismatch' in str(error)
else:
    raise SystemExit('semantic inference probe accepted unrelated text')

cpu = {
    'backend': 'transformers-cpu',
    'cases': [
        {
            'content': '4',
            'generated_token_ids': [19],
            'id': 'arithmetic',
        },
        {
            'content': 'Paris',
            'generated_token_ids': [59604],
            'id': 'capital',
        },
    ],
}
dcu = {
    'backend': 'transformers-cuda',
    'cases': [dict(case) for case in cpu['cases']],
}
http = {
    'backend': 'vllm-http',
    'cases': [
        {'content': case['content'], 'id': case['id']}
        for case in cpu['cases']
    ],
}
differential_tool.compare_transformers_records(cpu, dcu)
differential_tool.compare_http_record(cpu, http)
record = differential_tool.parse_probe_record(
    'diagnostic\n' + __import__('json').dumps(cpu) + '\n'
)
assert record == cpu
dcu['cases'][1]['generated_token_ids'] = [1]
try:
    differential_tool.compare_transformers_records(cpu, dcu)
except differential_tool.support.GateError as error:
    assert 'token IDs diverged' in str(error)
else:
    raise SystemExit('differential accepted token drift')
PY

printf 'z100l_numpy1_self_test=PASS\n'
