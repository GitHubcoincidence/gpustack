#!/usr/bin/env python3
"""Read-only preflight for the Z100L NumPy ABI compatibility layer."""

import json
import shlex
from pathlib import Path
from typing import Dict

import attention_stride_overlay
import compat_plan
import support
from compat_config import CompatConfig


def git_text(config: CompatConfig, *arguments: str) -> str:
    """Read one Git value from the 106 working tree."""
    result = support.run(['git', *arguments], cwd=config.repo)
    support.require(result.returncode == 0, f'git command failed: {arguments}')
    return result.stdout.strip()


def remote_script(config: CompatConfig) -> str:
    """Return the read-only host, source, cache, and network inventory."""
    accepted = str(config.accepted_source_build)
    artifact_checks = []
    for index, (name, digest) in enumerate(
        config.accepted_source_artifact_hashes.items()
    ):
        target = shlex.quote(f'{accepted}/{name}')
        artifact_checks.append(
            f'test "$(sha256sum {target} | cut -d\' \' -f1)" = {digest}\n'
            f'printf \'accepted_artifact_hash_{index}={digest}\\n\''
        )
    wheel_checks = []
    for index, wheel in enumerate(config.wheels):
        wheel_checks.append(
            f'''printf 'wheel_http_{index}=%s\n' "$(curl --head --location --silent \\
  --show-error --connect-timeout 30 --max-time 180 --retry 2 \\
  --retry-all-errors --retry-delay 3 --output /dev/null \\
  --write-out '%{{http_code}}' {shlex.quote(str(wheel['url']))})"'''
        )
    artifact_check_script = '\n'.join(artifact_checks)
    return f'''set -o errexit -o nounset -o pipefail
printf 'hostname=%s\n' "$(hostname)"
printf 'architecture=%s\n' "$(uname -m)"
printf 'data_available_bytes=%s\n' "$(df -B1 --output=avail /data | tail -n 1 | tr -d ' ')"
printf 'memory_available_bytes=%s\n' "$(awk '/^MemAvailable:/ {{print $2 * 1024}}' /proc/meminfo)"
printf 'source_head=%s\n' "$(git -C {shlex.quote(str(config.source_root))} rev-parse HEAD)"
printf 'source_dirty_files=%s\n' "$(git -C {shlex.quote(str(config.source_root))} status --porcelain | wc -l)"
printf 'requirements_common_sha256=%s\n' "$(sha256sum {shlex.quote(str(config.requirements_common))} | cut -d' ' -f1)"
printf 'attention_overlay_source_sha256=%s\n' "$(sha256sum {shlex.quote(str(config.source_root / config.attention_overlay_target))} | cut -d' ' -f1)"
printf 'numpy_requirement_lines=%s\n' "$(grep -c '^numpy$' {shlex.quote(str(config.requirements_common))})"
printf 'opencv_requirement_lines=%s\n' "$(grep -c '^opencv-python-headless >= 4.13.0    # required for video IO$' {shlex.quote(str(config.requirements_common))})"

test -d {shlex.quote(accepted)} && test ! -L {shlex.quote(accepted)}
test "$(readlink -f {shlex.quote(accepted)})" = {shlex.quote(accepted)}
test -f {shlex.quote(accepted + '/.complete')}
{artifact_check_script}
printf 'accepted_image_identity=%s\n' "$(tr -d '\\r\\n' < {shlex.quote(accepted + '/image-identity.txt')})"

for path in {shlex.quote(str(config.remote_root))} {shlex.quote(str(config.remote_run_root))}; do
  if [ -e "$path" ] || [ -L "$path" ]; then
    printf 'reserved_%s=exists\n' "$(basename "$path")"
  else
    printf 'reserved_%s=unused\n' "$(basename "$path")"
  fi
done
test -d {shlex.quote(str(config.remote_cache))} && test ! -L {shlex.quote(str(config.remote_cache))}
test "$(readlink -f {shlex.quote(str(config.remote_cache))})" = {shlex.quote(str(config.remote_cache))}
printf 'cache_metadata=%s\n' "$(stat -c '%a:%u:%g' {shlex.quote(str(config.remote_cache))})"
printf 'target_processes=%s\n' "$(pgrep -af '[d]ockerd.*z100l-source-build|[d]ockerd.*z100l-numpy1-attention-overlay|[d]ocker build.*z100l-numpy1-attention-overlay' | wc -l)"
printf 'target_main_containers=%s\n' "$(docker ps -aq --filter label={config.owner_label}={config.owner_value} | wc -l)"
{chr(10).join(wheel_checks)}
for tool in bash curl docker dockerd find findmnt git grep patch python3 readlink sha256sum sort stat timeout xargs; do
  if command -v "$tool" >/dev/null 2>&1; then
    printf 'tool_%s=present\n' "$tool"
  else
    printf 'tool_%s=missing\n' "$tool"
  fi
done
printf 'accelerator_gate=not-required-build-has-zero-device-mappings\n'
'''


def validate_remote_facts(config: CompatConfig, facts: Dict[str, str]) -> None:
    """Require the accepted image lineage and isolated host state."""
    support.require(facts.get('hostname') == config.hygon_hostname, 'hostname drifted')
    support.require(facts.get('architecture') == 'x86_64', 'architecture drifted')
    support.require(
        int(facts.get('data_available_bytes', '0'))
        >= config.minimum_data_available_bytes,
        '/data free space is below the compatibility gate',
    )
    support.require(
        int(facts.get('memory_available_bytes', '0'))
        >= config.minimum_memory_available_bytes,
        'available memory is below the compatibility gate',
    )
    support.require(facts.get('source_head') == config.source_commit, 'source drifted')
    support.require(facts.get('source_dirty_files') == '0', 'source worktree is dirty')
    support.require(
        facts.get('requirements_common_sha256') == config.requirements_common_sha256,
        'runtime requirements drifted',
    )
    support.require(
        facts.get('attention_overlay_source_sha256')
        == config.attention_overlay_source_sha256,
        'attention overlay source drifted',
    )
    support.require(
        facts.get('numpy_requirement_lines') == '1',
        'NumPy requirement identity drifted',
    )
    support.require(
        facts.get('opencv_requirement_lines') == '1',
        'OpenCV requirement identity drifted',
    )
    for index, digest in enumerate(config.accepted_source_artifact_hashes.values()):
        support.require(
            facts.get(f'accepted_artifact_hash_{index}') == digest,
            f'accepted source artifact {index} drifted',
        )
    support.require(
        facts.get('accepted_image_identity')
        == f'{config.accepted_base_image_id}|amd64|linux',
        'accepted image identity drifted',
    )
    for name in (config.remote_root.name, config.remote_run_root.name):
        support.require(
            facts.get(f'reserved_{name}') == 'unused', f'{name} is occupied'
        )
    support.require(facts.get('cache_metadata') == '710:0:0', 'cache drifted')
    support.require(facts.get('target_processes') == '0', 'target processes exist')
    support.require(
        facts.get('target_main_containers') == '0',
        'main Docker has compatibility containers',
    )
    for index in range(len(config.wheels)):
        support.require(
            facts.get(f'wheel_http_{index}') == '200',
            f'wheel {index} is unavailable',
        )
    for tool in (
        'bash',
        'curl',
        'docker',
        'dockerd',
        'find',
        'findmnt',
        'git',
        'grep',
        'patch',
        'python3',
        'readlink',
        'sha256sum',
        'sort',
        'stat',
        'timeout',
        'xargs',
    ):
        support.require(facts.get(f'tool_{tool}') == 'present', f'{tool} is missing')
    support.require(
        facts.get('accelerator_gate') == 'not-required-build-has-zero-device-mappings',
        'zero-device contract drifted',
    )


def main_docker_snapshot(config: CompatConfig) -> str:
    """Capture a canonical read-only main Docker inventory."""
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
    support.require(result.returncode == 0, 'main Docker snapshot failed')
    return support.canonicalize_docker_snapshot(result.stdout)


def run_preflight(expected_head: str, evidence_path: Path) -> int:
    """Validate and seal the final zero-device build prerequisites."""
    config = CompatConfig()
    evidence = support.Evidence(evidence_path)
    status = 'STOP'
    failed_step = 'initialization'
    try:
        failed_step = 'source'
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
        overlay_text = attention_stride_overlay.read_overlay(config)
        evidence.text('vllm-attention-segment-stride.patch', overlay_text)
        evidence.json(
            'source.json',
            {
                'head': expected_head,
                'tools': {
                    path.name: support.sha256_file(path)
                    for path in config.compat_tool_files()
                },
            },
        )

        failed_step = 'plan'
        plan = compat_plan.plan_value(config)
        plan['dockerd_argv'] = compat_plan.isolated_dockerd_command(config)
        plan['build_argv'] = compat_plan.build_command(config)
        plan['build_command'] = shlex.join(plan['build_argv'])
        dockerfile = compat_plan.dockerfile(config)
        dependency_patch = compat_plan.patch_script(config)
        image_audit = compat_plan.image_audit_script()
        pip_check_snapshot = compat_plan.pip_check_snapshot_script()
        pip_check_compare = compat_plan.pip_check_compare_script(config)
        support.require(plan['device_mappings'] == [], 'build plan maps devices')
        support.require(plan['docker_build_network'] == 'none', 'build is not offline')
        support.require('--network=none' in plan['build_argv'], 'build argv is online')
        support.require(
            plan['source_overlays']
            == [
                {
                    'target': str(config.attention_overlay_target),
                    'source_sha256': config.attention_overlay_source_sha256,
                    'patch_sha256': config.attention_overlay_sha256,
                    'patched_sha256': config.attention_overlay_patched_sha256,
                    'application': 'post-numpy1-python-source-replacement',
                }
            ],
            'attention overlay plan drifted',
        )
        support.require(
            dockerfile.startswith(f'FROM {config.accepted_base_image}\n'),
            'base image drifted',
        )
        support.require(
            dockerfile.index('install -m 0644 /tmp/attention-overlay-target.py')
            > dockerfile.index('python3 /tmp/image-audit.py'),
            'attention overlay is not applied after the NumPy1 audit',
        )
        for identity in (
            config.attention_overlay_source_sha256,
            config.attention_overlay_sha256,
            config.attention_overlay_patched_sha256,
        ):
            support.require(identity in dockerfile, 'overlay identity is not frozen')
        for forbidden in ('--device', '/dev/kfd', '/dev/dri'):
            support.require(
                forbidden not in dockerfile, f'Dockerfile contains {forbidden}'
            )
        support.require(
            '--no-index' in dockerfile, 'Dockerfile permits package network'
        )
        evidence.json('build-plan.json', plan)
        evidence.text('Dockerfile.review', dockerfile)
        evidence.text('patch-runtime-requirements.py', dependency_patch)
        evidence.text('image-audit.py', image_audit)
        evidence.text('pip-check-snapshot.py', pip_check_snapshot)
        evidence.text('pip-check-compare.py', pip_check_compare)

        failed_step = 'credential'
        support.private_file(config.ssh_key_file)

        failed_step = 'remote_host'
        remote = support.remote(config, remote_script(config), timeout=900)
        evidence.text('remote-inventory.stdout', remote.stdout)
        evidence.text('remote-inventory.stderr', remote.stderr)
        support.require(remote.returncode == 0, 'remote inventory failed')
        facts = support.parse_key_values(remote.stdout)
        validate_remote_facts(config, facts)
        evidence.json('remote-facts.json', facts)

        failed_step = 'main_docker'
        evidence.text('main-docker-baseline.stdout', main_docker_snapshot(config))
        status = 'PASS'
        failed_step = 'none'
    except Exception as error:
        evidence.text('failure.txt', f'{type(error).__name__}: {error}\n')
    finally:
        evidence.json(
            'result.json',
            {
                'failed_step': failed_step,
                'status': status,
                'zero_device_build': True,
            },
        )
        manifest = evidence.seal()
        print(
            json.dumps(
                {
                    'evidence': str(evidence.path),
                    'failed_step': failed_step,
                    'manifest_sha256': manifest,
                    'status': status,
                },
                indent=2,
                sort_keys=True,
            )
        )
    return 0 if status == 'PASS' else 1


def main() -> None:
    """Parse the reviewed source identity and evidence path."""
    import argparse

    parser = argparse.ArgumentParser()
    parser.add_argument('--expected-head', required=True)
    parser.add_argument('--evidence', required=True, type=Path)
    args = parser.parse_args()
    raise SystemExit(run_preflight(args.expected_head, args.evidence))


if __name__ == '__main__':
    main()
