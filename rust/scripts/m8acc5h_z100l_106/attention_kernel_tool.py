#!/usr/bin/env python3
"""Govern the model-free Z100L unified-attention kernel differential."""

import argparse
import hashlib
import json
import os
import re
import shlex
from pathlib import Path
from typing import Any, Dict, Optional

from attention_kernel_config import AttentionKernelConfig
import attention_kernel_probe
import preflight
import runtime_tool
import support


def plan_value(config: AttentionKernelConfig) -> Dict[str, Any]:
    """Return the complete no-side-effect kernel differential plan."""
    name = f'{config.container_prefix}-probe'
    return {
        'authorization_stage': config.authorization_stage,
        'container': name,
        'container_arguments': runtime_tool.common_container_args(
            config, name, 'none', devices=True, model=False
        ),
        'devices': [str(path) for path in config.device_paths],
        'image_id': config.image_id,
        'matrix': {
            'block_size': config.block_size,
            'decode_kv_lengths': config.decode_kv_lengths,
            'dtypes': list(attention_kernel_probe.DTYPES),
            'head_size': config.head_size,
            'kv_heads': config.kv_heads,
            'prefill_query_length': config.prefill_query_length,
            'query_heads': config.query_heads,
            'runs_per_case': config.runs_per_case,
            'seed': config.seed,
            'tolerances': config.tolerances,
        },
        'model_mount': False,
        'network': 'none',
        'planned_cases': attention_kernel_probe.planned_cases(),
        'server_resources': False,
        'vllm_environment': config.vllm_environment,
    }


def parse_probe_record(stdout: str) -> Dict[str, Any]:
    """Extract the final orchestration record from container output."""
    for line in reversed(stdout.splitlines()):
        try:
            value = json.loads(line)
        except json.JSONDecodeError:
            continue
        if isinstance(value, dict) and isinstance(value.get('cases'), list):
            return value
    raise support.GateError('kernel probe emitted no orchestration record')


def validate_probe_record(record: Dict[str, Any]) -> None:
    """Require the complete frozen matrix without requiring kernels to pass."""
    expected = [case['id'] for case in attention_kernel_probe.planned_cases()]
    actual = [case.get('case_id') for case in record['cases']]
    support.require(actual == expected, 'kernel probe case matrix drifted')
    support.require(
        record.get('summary', {}).get('planned_cases') == len(expected),
        'kernel probe summary is incomplete',
    )
    for case in record['cases']:
        support.require(
            case.get('status') in {'comparison', 'execution_error', 'timeout'},
            f'invalid case status: {case.get("case_id")}',
        )
        if case.get('status') == 'comparison':
            support.require(
                len(case.get('runs', [])) == attention_kernel_probe.RUNS_PER_CASE,
                f'incomplete run count: {case.get("case_id")}',
            )


def run_kernel_probe(
    config: AttentionKernelConfig, evidence: support.Evidence
) -> Dict[str, Any]:
    """Run the frozen matrix in one device-isolated, model-free container."""
    name = f'{config.container_prefix}-probe'
    environment = ' '.join(
        f'{key}={shlex.quote(value)}'
        for key, value in sorted(config.vllm_environment.items())
    )
    command = (
        runtime_tool.device_contract(config)
        + f'\nexport {environment}'
        + '\npython3 /opt/z100l-probes/attention_kernel_probe.py orchestrate'
    )
    arguments = runtime_tool.common_container_args(
        config, name, 'none', devices=True, model=False
    )
    arguments.extend([config.image_id, '-ceu', command])
    result = runtime_tool.evidence_remote(
        config,
        evidence,
        'attention-kernel-run',
        'set -o errexit -o nounset -o pipefail\n' + shlex.join(arguments) + '\n',
        timeout=14_000,
        check=False,
    )
    try:
        record = parse_probe_record(result.stdout)
        validate_probe_record(record)
    finally:
        runtime_tool.remove_container(config, evidence, name, 'attention-kernel')
    support.require(result.returncode == 0, 'attention kernel container failed')
    smi = runtime_tool.evidence_remote(
        config,
        evidence,
        'attention-kernel-hy-smi-after',
        '/opt/hyhal/bin/hy-smi\n',
        timeout=120,
    )
    support.require(
        re.search(r'^1\s+.*\s0%\s+0\.0%\s+Normal\s*$', smi.stdout, re.MULTILINE)
        is not None,
        'DCU1 did not remain idle during the kernel differential',
    )
    return record


def execute(
    args: argparse.Namespace, config: Optional[AttentionKernelConfig] = None
) -> int:
    """Run the authorized kernel differential and always converge through cleanup."""
    if config is None:
        config = AttentionKernelConfig()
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
        failed_step = 'attention_kernel_differential'
        result = run_kernel_probe(config, evidence)
        evidence.json('attention-kernel-result.json', result)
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
        print(f'attention_kernel_status={status}')
        print(f'evidence={evidence.path}')
        print(f'manifest_sha256={manifest_sha}')
    return exit_code


def build_parser() -> argparse.ArgumentParser:
    """Build the explicit kernel differential command surface."""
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


def dispatch(args: argparse.Namespace, config: AttentionKernelConfig) -> int:
    """Dispatch one command against an explicitly frozen candidate config."""
    if args.command == 'plan':
        print(json.dumps(plan_value(config), indent=2, sort_keys=True))
        return 0
    if args.command == 'preflight':
        return preflight.run_preflight(args.expected_head, args.evidence, config)
    if args.command == 'execute':
        return execute(args, config)
    if args.command == 'cleanup':
        return runtime_tool.cleanup_command(args, config)
    return runtime_tool.post_audit(args, config)


def main() -> None:
    """Dispatch the historical NumPy1 candidate command surface."""
    args = build_parser().parse_args()
    raise SystemExit(dispatch(args, AttentionKernelConfig()))


if __name__ == '__main__':
    main()
