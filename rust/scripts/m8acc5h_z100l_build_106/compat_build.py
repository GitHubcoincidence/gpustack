#!/usr/bin/env python3
"""Authorize, build, clean, and audit the Z100L compatibility layer."""

import argparse
import json
import subprocess
from pathlib import Path
from typing import Any, Dict

import compat_preflight
import compat_runtime_tool
import support
from compat_config import CompatConfig


def git_text(config: CompatConfig, *arguments: str) -> str:
    """Read one Git value from the 106 working tree."""
    result = support.run(['git', *arguments], cwd=config.repo)
    support.require(result.returncode == 0, f'git command failed: {arguments}')
    return result.stdout.strip()


def validate_local_source(config: CompatConfig, expected_head: str) -> None:
    """Require the exact reviewed Git state before mutation."""
    support.require(
        git_text(config, 'branch', '--show-current') == 'codex/rust-worker',
        'branch drifted',
    )
    support.require(
        git_text(config, 'rev-parse', 'HEAD') == expected_head, 'HEAD drifted'
    )
    support.require(
        git_text(config, 'rev-parse', 'origin/codex/rust-worker') == expected_head,
        'origin reference drifted',
    )
    support.require(
        git_text(config, 'status', '--porcelain') == '', 'worktree is dirty'
    )


def evidence_remote(
    config: CompatConfig,
    evidence: support.Evidence,
    name: str,
    script: str,
    timeout: int,
) -> subprocess.CompletedProcess[str]:
    """Run one remote program and preserve both output streams."""
    result = support.remote(config, script, timeout=timeout)
    evidence.text(f'{name}.stdout', result.stdout)
    evidence.text(f'{name}.stderr', result.stderr)
    evidence.text(f'{name}.exit', f'{result.returncode}\n')
    return result


def main_docker_snapshot(config: CompatConfig) -> subprocess.CompletedProcess[str]:
    """Capture the main Docker inventory without changing it."""
    result = support.remote(
        config,
        '''set -o errexit -o nounset -o pipefail
printf '[containers]\n'
docker ps -a --no-trunc --format '{{json .}}' | sort
printf '[images]\n'
docker image ls --no-trunc --digests --format '{{json .}}' | sort
''',
        timeout=120,
    )
    if result.returncode == 0:
        result.stdout = support.canonicalize_docker_snapshot(result.stdout)
    return result


def run_cleanup(evidence_path: Path, keep_output: bool) -> int:
    """Perform an independently callable exact compatibility cleanup."""
    config = CompatConfig()
    evidence = support.Evidence(evidence_path)
    result = evidence_remote(
        config,
        evidence,
        'cleanup',
        compat_runtime_tool.cleanup_script(config, keep_output),
        900,
    )
    status = 'PASS' if result.returncode == 0 else 'FAIL'
    evidence.json('result.json', {'keep_output': keep_output, 'status': status})
    manifest = evidence.seal()
    print(json.dumps({'manifest_sha256': manifest, 'status': status}, indent=2))
    return 0 if status == 'PASS' else 1


def run_build(
    expected_head: str,
    preflight_evidence: Path,
    preflight_manifest_sha256: str,
    authorization: Path,
    evidence_path: Path,
) -> int:
    """Run the authorized build and always converge afterward."""
    config = CompatConfig()
    evidence = support.Evidence(evidence_path)
    state: Dict[str, Any] = {
        'failed_step': 'initialization',
        'status': 'FAIL',
        'window_entered': False,
    }
    baseline = ''
    try:
        validate_local_source(config, expected_head)
        support.verify_manifest(preflight_evidence, preflight_manifest_sha256)
        support.validate_authorization(
            authorization,
            expected_head,
            preflight_manifest_sha256,
            config.authorization_stage,
        )
        evidence.json(
            'binding.json',
            {
                'authorization_stage': config.authorization_stage,
                'expected_head': expected_head,
                'preflight_manifest_sha256': preflight_manifest_sha256,
            },
        )

        state['failed_step'] = 'pre_mutation_gate'
        facts_result = evidence_remote(
            config,
            evidence,
            'pre-mutation-facts',
            compat_preflight.remote_script(config),
            900,
        )
        support.require(facts_result.returncode == 0, 'pre-mutation inventory failed')
        compat_preflight.validate_remote_facts(
            config, support.parse_key_values(facts_result.stdout)
        )
        baseline_result = main_docker_snapshot(config)
        evidence.text('pre-mutation-main-docker.stdout', baseline_result.stdout)
        evidence.text('pre-mutation-main-docker.stderr', baseline_result.stderr)
        evidence.text(
            'pre-mutation-main-docker.exit', f'{baseline_result.returncode}\n'
        )
        support.require(baseline_result.returncode == 0, 'main Docker snapshot failed')
        baseline = baseline_result.stdout
        expected_baseline = (
            preflight_evidence / 'main-docker-baseline.stdout'
        ).read_text(encoding='utf-8')
        support.require(baseline == expected_baseline, 'main Docker identity drifted')

        state['failed_step'] = 'offline_compatibility_build'
        state['window_entered'] = True
        authorization.unlink()
        formal = evidence_remote(
            config,
            evidence,
            'compatibility-build',
            compat_runtime_tool.build_script(config),
            3_600,
        )
        support.require(formal.returncode == 0, 'compatibility build failed')
        state['failed_step'] = 'none'
        state['status'] = 'PASS'
    except Exception as error:
        evidence.text('failure.txt', f'{type(error).__name__}: {error}\n')
    finally:
        cleanup = evidence_remote(
            config,
            evidence,
            'cleanup',
            compat_runtime_tool.cleanup_script(config, state['status'] == 'PASS'),
            900,
        )
        if cleanup.returncode != 0:
            state['status'] = 'FAIL'
            state['failed_step'] = 'cleanup'
        audit = evidence_remote(
            config,
            evidence,
            'post-audit',
            compat_runtime_tool.post_audit_script(config, state['status'] == 'PASS'),
            900,
        )
        if audit.returncode != 0:
            state['status'] = 'FAIL'
            state['failed_step'] = 'post_audit'
        if baseline:
            after = main_docker_snapshot(config)
            evidence.text('post-main-docker.stdout', after.stdout)
            evidence.text('post-main-docker.stderr', after.stderr)
            evidence.text('post-main-docker.exit', f'{after.returncode}\n')
            if after.returncode != 0 or after.stdout != baseline:
                state['status'] = 'FAIL'
                state['failed_step'] = 'main_docker_post_audit'
        evidence.json('result.json', state)
        manifest = evidence.seal()
        print(
            json.dumps(
                {
                    'evidence': str(evidence.path),
                    'manifest_sha256': manifest,
                    **state,
                },
                indent=2,
                sort_keys=True,
            )
        )
    return 0 if state['status'] == 'PASS' else 1


def main() -> None:
    """Parse formal or cleanup-only mode."""
    parser = argparse.ArgumentParser()
    parser.add_argument('--cleanup-only', action='store_true')
    parser.add_argument('--keep-output', action='store_true')
    parser.add_argument('--expected-head')
    parser.add_argument('--preflight-evidence', type=Path)
    parser.add_argument('--preflight-manifest-sha256')
    parser.add_argument('--authorization', type=Path)
    parser.add_argument('--evidence', required=True, type=Path)
    args = parser.parse_args()
    if args.cleanup_only:
        raise SystemExit(run_cleanup(args.evidence, args.keep_output))
    required = (
        args.expected_head,
        args.preflight_evidence,
        args.preflight_manifest_sha256,
        args.authorization,
    )
    if any(value is None for value in required):
        parser.error(
            'formal mode requires HEAD, preflight, manifest, and authorization'
        )
    raise SystemExit(
        run_build(
            args.expected_head,
            args.preflight_evidence,
            args.preflight_manifest_sha256,
            args.authorization,
            args.evidence,
        )
    )


if __name__ == '__main__':
    main()
