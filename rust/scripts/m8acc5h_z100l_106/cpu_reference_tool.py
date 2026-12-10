#!/usr/bin/env python3
"""Preflight, execute, clean, and audit the zero-device CPU reference."""

import argparse
import hashlib
import json
import os
import shlex
from pathlib import Path
from typing import Any, Dict

from cpu_reference_config import CpuReferenceConfig
import preflight
import runtime_tool
import support


def plan_value(config: CpuReferenceConfig) -> Dict[str, Any]:
    """Return the complete no-side-effect CPU reference plan."""
    name = f'{config.container_prefix}-model'
    arguments = runtime_tool.common_container_args(
        config,
        name,
        'none',
        devices=False,
        model=True,
    )
    return {
        'authorization_stage': config.authorization_stage,
        'container': name,
        'container_arguments': arguments,
        'devices': [],
        'image_id': config.image_id,
        'model_path': str(config.model_path),
        'network': 'none',
        'probe': str(config.probe_files()[0]),
    }


def cpu_reference_phase(
    config: CpuReferenceConfig, evidence: support.Evidence
) -> None:
    """Run the frozen model on CPU without exposing accelerator devices."""
    name = f'{config.container_prefix}-model'
    command = (
        'test ! -e /dev/kfd\n'
        'test ! -e /dev/mkfd\n'
        'test ! -e /dev/dri/card1\n'
        'test ! -e /dev/dri/renderD128\n'
        'python3 /opt/z100l-probes/cpu_reference_probe.py '
        '--model-path /models/qwen25'
    )
    arguments = runtime_tool.common_container_args(
        config,
        name,
        'none',
        devices=False,
        model=True,
    )
    arguments.extend([config.image_id, '-ceu', command])
    result = runtime_tool.evidence_remote(
        config,
        evidence,
        'cpu-reference-run',
        'set -o errexit -o nounset -o pipefail\n' + shlex.join(arguments) + '\n',
        timeout=3600,
        check=False,
    )
    try:
        runtime_tool.remove_container(
            config, evidence, name, 'cpu-reference'
        )
    finally:
        support.require(result.returncode == 0, 'CPU reference failed')


def execute(args: argparse.Namespace) -> int:
    """Run the authorized CPU reference and always converge through cleanup."""
    config = CpuReferenceConfig()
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
        failed_step = 'cpu_reference'
        cpu_reference_phase(config, evidence)
        status = 'PASS'
        failed_step = 'none'
        exit_code = 0
    except Exception as error:
        evidence.text('failure.txt', f'{type(error).__name__}: {error}\n')
    finally:
        if state['window_entered']:
            try:
                runtime_tool.cleanup_remote(
                    config, evidence, 'automatic-cleanup'
                )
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
        print(f'cpu_reference_status={status}')
        print(f'evidence={evidence.path}')
        print(f'manifest_sha256={manifest_sha}')
    return exit_code


def build_parser() -> argparse.ArgumentParser:
    """Build the explicit CPU reference command surface."""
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
    """Dispatch the selected CPU reference stage."""
    args = build_parser().parse_args()
    config = CpuReferenceConfig()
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
