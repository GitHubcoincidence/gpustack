#!/usr/bin/env python3
"""Run the CPU, direct-DCU, and vLLM natural-prompt differential."""

import argparse
import hashlib
import json
import os
import re
import shlex
from pathlib import Path
from typing import Any, Dict

from differential_config import DifferentialConfig
import preflight
import runtime_tool
import support


def plan_value(config: DifferentialConfig) -> Dict[str, Any]:
    """Return the complete no-side-effect differential plan."""
    cpu_name = f'{config.container_prefix}-cpu'
    dcu_name = f'{config.container_prefix}-dcu'
    vllm_name = f'{config.container_prefix}-vllm'
    return {
        'authorization_stage': config.authorization_stage,
        'containers': [cpu_name, dcu_name, vllm_name],
        'cpu_arguments': runtime_tool.common_container_args(
            config, cpu_name, 'none', devices=False, model=True
        ),
        'dcu_arguments': runtime_tool.common_container_args(
            config, dcu_name, 'none', devices=True, model=True
        ),
        'devices': [str(path) for path in config.device_paths],
        'image_id': config.image_id,
        'model_path': str(config.model_path),
        'phases': [
            'cpu-fp32-transformers-baseline',
            'single-dcu-bf16-transformers-comparison',
            'single-dcu-bf16-vllm-comparison',
            'exact-cleanup-and-post-audit',
        ],
        'probe': str(config.probe_files()[0]),
        'vllm_port': config.vllm_port,
    }


def parse_probe_record(stdout: str) -> Dict[str, Any]:
    """Parse the final JSON record while preserving preceding diagnostics."""
    for line in reversed(stdout.splitlines()):
        try:
            value = json.loads(line)
        except json.JSONDecodeError:
            continue
        if isinstance(value, dict) and isinstance(value.get('cases'), list):
            return value
    raise support.GateError('natural prompt probe emitted no JSON record')


def compare_transformers_records(cpu: Dict[str, Any], dcu: Dict[str, Any]) -> None:
    """Require greedy DCU text and token IDs to match the CPU baseline."""
    support.require(cpu.get('backend') == 'transformers-cpu', 'CPU backend drifted')
    support.require(
        dcu.get('backend') == 'transformers-cuda', 'direct DCU backend drifted'
    )
    cpu_cases = {case['id']: case for case in cpu['cases']}
    dcu_cases = {case['id']: case for case in dcu['cases']}
    support.require(cpu_cases.keys() == dcu_cases.keys(), 'case identities drifted')
    for case_id, cpu_case in cpu_cases.items():
        dcu_case = dcu_cases[case_id]
        support.require(
            dcu_case.get('content') == cpu_case.get('content'),
            f'direct DCU text diverged for {case_id}',
        )
        support.require(
            dcu_case.get('generated_token_ids') == cpu_case.get('generated_token_ids'),
            f'direct DCU token IDs diverged for {case_id}',
        )


def compare_http_record(cpu: Dict[str, Any], http: Dict[str, Any]) -> None:
    """Require vLLM text to match the accepted CPU natural answers."""
    support.require(http.get('backend') == 'vllm-http', 'vLLM backend drifted')
    cpu_cases = {case['id']: case['content'] for case in cpu['cases']}
    http_cases = {case['id']: case['content'] for case in http['cases']}
    support.require(http_cases == cpu_cases, 'vLLM text diverged from CPU baseline')


def run_transformers_phase(
    config: DifferentialConfig,
    evidence: support.Evidence,
    device: str,
) -> Dict[str, Any]:
    """Run and preserve one direct Transformers phase."""
    suffix = 'cpu' if device == 'cpu' else 'dcu'
    name = f'{config.container_prefix}-{suffix}'
    if device == 'cpu':
        contract = (
            'test ! -e /dev/kfd\n'
            'test ! -e /dev/mkfd\n'
            'test ! -e /dev/dri/card1\n'
            'test ! -e /dev/dri/renderD128\n'
        )
        devices = False
        prefix = 'cpu-transformers'
    else:
        contract = runtime_tool.device_contract(config) + '\n'
        contract += 'export VLLM_DCU_BF16=1\n' 'export VLLM_ROCM_USE_SKINNY_GEMM=0\n'
        devices = True
        prefix = 'dcu-transformers'
    command = (
        contract
        + 'python3 /opt/z100l-probes/natural_prompt_probe.py transformers '
        + f'--device {device} --model-path /models/qwen25'
    )
    arguments = runtime_tool.common_container_args(
        config, name, 'none', devices=devices, model=True
    )
    arguments.extend([config.image_id, '-ceu', command])
    result = runtime_tool.evidence_remote(
        config,
        evidence,
        f'{prefix}-run',
        'set -o errexit -o nounset -o pipefail\n' + shlex.join(arguments) + '\n',
        timeout=3600,
        check=False,
    )
    try:
        record = parse_probe_record(result.stdout)
        evidence.json(f'{prefix}-record.json', record)
    finally:
        runtime_tool.remove_container(config, evidence, name, prefix)
    support.require(result.returncode == 0, f'{prefix} failed')
    return record


def run_vllm_phase(
    config: DifferentialConfig, evidence: support.Evidence
) -> Dict[str, Any]:
    """Run vLLM on DCU0 and preserve the natural-prompt record."""
    name = f'{config.container_prefix}-vllm'
    environment = ' '.join(
        f'{key}={shlex.quote(value)}'
        for key, value in sorted(config.vllm_environment.items())
    )
    command = (
        runtime_tool.device_contract(config)
        + f'\nexport {environment}'
        + '\nexec vllm serve /models/qwen25 '
        + f'--host 127.0.0.1 --port {config.vllm_port} '
        + f'--served-model-name {config.served_model_name} '
        + '--tensor-parallel-size 1 --max-model-len 2048 '
        + '--gpu-memory-utilization 0.5 --dtype bfloat16 --enforce-eager'
    )
    arguments = runtime_tool.common_container_args(
        config, name, 'host', devices=True, model=True
    )
    arguments.extend(['--detach', config.image_id, '-ceu', command])
    start = runtime_tool.evidence_remote(
        config,
        evidence,
        'natural-vllm-start',
        'set -o errexit -o nounset -o pipefail\n' + shlex.join(arguments) + '\n',
        timeout=120,
    )
    support.require(
        re.fullmatch(r'[0-9a-f]{64}', start.stdout.strip()) is not None,
        'natural vLLM container ID is invalid',
    )
    try:
        readiness = f'''set -o errexit -o nounset -o pipefail
for _ in $(seq 1 900); do
  state="$(docker --host unix://{config.remote_docker_socket} inspect {name} --format '{{{{.State.Status}}}}')"
  if [ "$state" != running ]; then
    docker --host unix://{config.remote_docker_socket} logs {name} >&2 || true
    exit 31
  fi
  code="$(curl --silent --output /dev/null --write-out '%{{http_code}}' --max-time 3 http://127.0.0.1:{config.vllm_port}/health || true)"
  if [ "$code" = 200 ]; then
    printf 'health_http=200\n'
    exit 0
  fi
  sleep 1
done
exit 32
'''
        runtime_tool.evidence_remote(
            config,
            evidence,
            'natural-vllm-readiness',
            readiness,
            timeout=960,
        )
        probe = f'''set -o errexit -o nounset -o pipefail
python3 {config.remote_root}/probes/natural_prompt_probe.py http \
  --base-url http://127.0.0.1:{config.vllm_port} \
  --model {config.served_model_name}
'''
        result = runtime_tool.evidence_remote(
            config,
            evidence,
            'natural-vllm-inference',
            probe,
            timeout=180,
            check=False,
        )
        record = parse_probe_record(result.stdout)
        evidence.json('natural-vllm-record.json', record)
        support.require(result.returncode == 0, 'natural vLLM inference failed')
        smi = runtime_tool.evidence_remote(
            config,
            evidence,
            'natural-hy-smi-during-vllm',
            '/opt/hyhal/bin/hy-smi\n',
            timeout=120,
        )
        support.require(
            re.search(
                r'^1\s+.*\s0%\s+0\.0%\s+Normal\s*$',
                smi.stdout,
                re.MULTILINE,
            )
            is not None,
            'DCU1 did not remain idle during natural vLLM',
        )
        return record
    finally:
        runtime_tool.remove_container(config, evidence, name, 'natural-vllm')


def execute(args: argparse.Namespace) -> int:
    """Run the authorized differential and always converge through cleanup."""
    config = DifferentialConfig()
    evidence = support.Evidence(args.evidence)
    state: Dict[str, Any] = {'window_entered': False}
    status = 'FAIL'
    failed_step = 'validation'
    exit_code = 1
    authorization_valid = False
    try:
        authorization = runtime_tool.validate_inputs(
            config,
            args.expected_head,
            args.preflight,
            args.preflight_sha,
            args.authorization,
        )
        authorization_valid = True
        evidence.json(
            'authorization-identity.json',
            {
                'nonce_sha256': hashlib.sha256(
                    authorization['nonce'].encode('utf-8')
                ).hexdigest(),
                'stage': config.authorization_stage,
            },
        )
        failed_step = 'pre_mutation_gate'
        runtime_tool.remote_pre_mutation_gate(config, evidence, args.preflight)
        failed_step = 'prepare_remote'
        state['window_entered'] = True
        evidence.json('state.json', state)
        runtime_tool.prepare_remote(config, evidence)
        failed_step = 'start_docker'
        runtime_tool.start_docker(config, evidence)
        failed_step = 'cpu_transformers'
        cpu = run_transformers_phase(config, evidence, 'cpu')
        failed_step = 'dcu_transformers'
        dcu = run_transformers_phase(config, evidence, 'cuda')
        failed_step = 'transformers_comparison'
        compare_transformers_records(cpu, dcu)
        evidence.text('transformers-comparison.txt', 'status=PASS\n')
        failed_step = 'vllm'
        http = run_vllm_phase(config, evidence)
        failed_step = 'vllm_comparison'
        compare_http_record(cpu, http)
        evidence.text('vllm-comparison.txt', 'status=PASS\n')
        status = 'PASS'
        failed_step = 'none'
        exit_code = 0
    except Exception as error:
        evidence.text('failure.txt', f'{type(error).__name__}: {error}\n')
    finally:
        if state['window_entered']:
            try:
                runtime_tool.cleanup_remote(config, evidence, 'automatic-cleanup')
            except Exception as error:
                status = 'FAIL'
                exit_code = 1
                evidence.text(
                    'cleanup-failure.txt', f'{type(error).__name__}: {error}\n'
                )
        if authorization_valid:
            try:
                os.unlink(args.authorization)
                evidence.text('authorization-retired.txt', 'retired=true\n')
            except OSError as error:
                status = 'FAIL'
                exit_code = 1
                evidence.text(
                    'authorization-retirement-failure.txt',
                    f'{type(error).__name__}: {error}\n',
                )
        evidence.text(
            'result.txt',
            f'status={status}\n'
            f'stage={config.result_stage}\n'
            f'failed_step={failed_step}\n'
            f'window_entered={int(state["window_entered"])}\n',
        )
        manifest_sha = evidence.seal()
        print(f'differential_status={status}')
        print(f'evidence={evidence.path}')
        print(f'manifest_sha256={manifest_sha}')
    return exit_code


def build_parser() -> argparse.ArgumentParser:
    """Build the explicit differential command surface."""
    parser = argparse.ArgumentParser()
    subcommands = parser.add_subparsers(dest='command', required=True)
    subcommands.add_parser('plan')
    preflight_parser = subcommands.add_parser('preflight')
    preflight_parser.add_argument('--expected-head', required=True)
    preflight_parser.add_argument('--evidence', required=True, type=Path)
    execute_parser = subcommands.add_parser('execute')
    execute_parser.add_argument('--expected-head', required=True)
    execute_parser.add_argument('--preflight', required=True, type=Path)
    execute_parser.add_argument('--preflight-sha', required=True)
    execute_parser.add_argument('--authorization', required=True, type=Path)
    execute_parser.add_argument('--evidence', required=True, type=Path)
    cleanup_parser = subcommands.add_parser('cleanup')
    cleanup_parser.add_argument('--evidence', required=True, type=Path)
    audit_parser = subcommands.add_parser('post-audit')
    audit_parser.add_argument('--preflight', required=True, type=Path)
    audit_parser.add_argument('--preflight-sha', required=True)
    audit_parser.add_argument('--evidence', required=True, type=Path)
    return parser


def main() -> None:
    """Dispatch the selected differential stage."""
    args = build_parser().parse_args()
    config = DifferentialConfig()
    if args.command == 'plan':
        print(json.dumps(plan_value(config), indent=2, sort_keys=True))
        raise SystemExit(0)
    if args.command == 'preflight':
        raise SystemExit(
            preflight.run_preflight(args.expected_head, args.evidence, config)
        )
    if args.command == 'execute':
        raise SystemExit(execute(args))
    if args.command == 'cleanup':
        raise SystemExit(runtime_tool.cleanup_command(args, config))
    raise SystemExit(runtime_tool.post_audit(args, config))


if __name__ == '__main__':
    main()
