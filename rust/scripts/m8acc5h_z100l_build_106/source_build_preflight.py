#!/usr/bin/env python3
"""Read-only preflight for the offline Z100L gfx906 source build."""

import json
import shlex
from pathlib import Path
from typing import Dict

import attention_stride_overlay
import build_plan
from config import Config
import support


def git_text(config: Config, *arguments: str) -> str:
    """Read one Git value from the 106 working tree."""
    result = support.run(['git', *arguments], cwd=config.repo)
    support.require(result.returncode == 0, f'git command failed: {arguments}')
    return result.stdout.strip()


def remote_script(config: Config) -> str:
    """Return the read-only inventory for the completed dependency lock."""
    source_hashes = []
    for index, (name, digest) in enumerate(config.source_hashes.items()):
        path = shlex.quote(str(config.source_root / name))
        source_hashes.append(
            f'test "$(sha256sum {path} | cut -d\' \' -f1)" = "{digest}"\n'
            f'printf \'source_hash_{index}={digest}\\n\''
        )
    source_hash_script = '\n'.join(source_hashes)
    lock = shlex.quote(str(config.remote_lock))
    build = shlex.quote(str(config.remote_build))
    build_temp = shlex.quote(str(config.remote_build_temp))
    run_root = shlex.quote(str(config.remote_run_root))
    cache = shlex.quote(str(config.remote_cache))
    source = shlex.quote(str(config.source_root))
    return f'''set -o errexit -o nounset -o pipefail
printf 'hostname=%s\n' "$(hostname)"
printf 'architecture=%s\n' "$(uname -m)"
printf 'data_available_bytes=%s\n' "$(df -B1 --output=avail /data | tail -n 1 | tr -d ' ')"
printf 'memory_available_bytes=%s\n' "$(awk '/^MemAvailable:/ {{print $2 * 1024}}' /proc/meminfo)"
printf 'source_head=%s\n' "$(git -C {source} rev-parse HEAD)"
printf 'source_tag=%s\n' "$(git -C {source} describe --tags --exact-match HEAD)"
printf 'source_dirty_files=%s\n' "$(git -C {source} status --porcelain | wc -l)"
printf 'source_version=%s\n' "$(tr -d '\\r\\n' < {source}/vllm/VERSION)"
{source_hash_script}

test -d {lock} && test ! -L {lock}
test "$(readlink -f {lock})" = {lock}
printf 'lock_metadata=%s\n' "$(stat -c '%a:%u:%g' {lock})"
test -f {lock}/.complete
(cd {lock} && sha256sum -c lock-files.sha256 >/dev/null)
(cd {lock} && sha256sum -c wheelhouse.sha256 >/dev/null)
printf 'lock_files=%s\n' "$(wc -l < {lock}/lock-files.sha256 | tr -d ' ')"
printf 'wheelhouse_files=%s\n' "$(wc -l < {lock}/wheelhouse.sha256 | tr -d ' ')"
printf 'lock_source_commit=%s\n' "$(tr -d '\\r\\n' < {lock}/source-commit.txt)"
printf 'lock_triton_commit=%s\n' "$(tr -d '\\r\\n' < {lock}/triton-commit.txt)"
printf 'lock_base_image_id=%s\n' "$(tr -d '\\r\\n' < {lock}/base-image-id.txt)"
python3 - {lock}/lock-summary.json <<'PY'
import json
import sys

value = json.load(open(sys.argv[1], encoding='utf-8'))
print(f"lock_archive_count={{value['archive_count']}}")
print(f"lock_package_count={{value['package_count']}}")
print(f"lock_torch_version={{value['vendor_overrides']['torch']['version']}}")
print(f"lock_triton_version={{value['vendor_overrides']['triton']['version']}}")
PY

for path in {build} {build_temp} {run_root}; do
  if [ -e "$path" ] || [ -L "$path" ]; then
    printf 'reserved_%s=exists\n' "$(basename "$path")"
  else
    printf 'reserved_%s=unused\n' "$(basename "$path")"
  fi
done
test -d {cache} && test ! -L {cache}
test "$(readlink -f {cache})" = {cache}
printf 'cache_metadata=%s\n' "$(stat -c '%a:%u:%g' {cache})"
printf 'target_processes=%s\n' "$(pgrep -af '[d]ockerd.*z100l-source-build|[d]ocker build.*z100l-source-build|[s]etup.py build_ext.*gfx906|[t]riton-gfx906-src' | wc -l)"
printf 'target_main_containers=%s\n' "$(docker ps -aq --filter label={config.owner_label}={config.owner_value} | wc -l)"
printf 'triton_commit_http=%s\n' "$(curl --head --location --silent --show-error --connect-timeout 30 --max-time 180 --retry 2 --retry-all-errors --retry-delay 5 --output /dev/null --write-out '%{{http_code}}' https://github.com/triton-lang/triton/commit/{config.triton_commit})"
printf 'triton_archive_http=%s\n' "$(curl --head --location --silent --show-error --connect-timeout 30 --max-time 180 --retry 2 --retry-all-errors --retry-delay 5 --output /dev/null --write-out '%{{http_code}}' {config.triton_archive_url})"
printf 'triton_llvm_archive_http=%s\n' "$(curl --head --location --silent --show-error --connect-timeout 30 --max-time 180 --retry 2 --retry-all-errors --retry-delay 5 --output /dev/null --write-out '%{{http_code}}' {config.triton_llvm_archive_url})"
printf 'triton_llvm_archive_bytes=%s\n' "$(curl --head --location --silent --show-error --connect-timeout 30 --max-time 180 --retry 2 --retry-all-errors --retry-delay 5 {config.triton_llvm_archive_url} | tr -d '\r' | awk 'tolower($1)=="content-length:" {{value=$2}} END {{print value}}')"
printf 'triton_kernels_commit_http=%s\n' "$(curl --head --location --silent --show-error --connect-timeout 30 --max-time 180 --retry 2 --retry-all-errors --retry-delay 5 --output /dev/null --write-out '%{{http_code}}' {config.triton_kernels_repository}/commit/{config.triton_kernels_commit})"
printf 'triton_kernels_archive_http=%s\n' "$(curl --head --location --silent --show-error --connect-timeout 30 --max-time 180 --retry 2 --retry-all-errors --retry-delay 5 --output /dev/null --write-out '%{{http_code}}' {config.triton_kernels_archive_url})"
for tool in bash cat curl docker dockerd file find findmnt git grep gzip patch python3 readelf readlink sha256sum sort stat tar timeout xargs; do
  if command -v "$tool" >/dev/null 2>&1; then
    printf 'tool_%s=present\n' "$tool"
  else
    printf 'tool_%s=missing\n' "$tool"
  fi
done
printf 'accelerator_gate=not-required-build-has-zero-device-mappings\n'
'''


def validate_remote_facts(config: Config, facts: Dict[str, str]) -> None:
    """Require the frozen lock, source, host, and isolation identities."""
    support.require(facts.get('hostname') == config.hygon_hostname, 'hostname drifted')
    support.require(facts.get('architecture') == 'x86_64', 'architecture drifted')
    support.require(
        int(facts.get('data_available_bytes', '0'))
        >= config.minimum_post_lock_available_bytes,
        '/data free space is below the source-build gate',
    )
    support.require(
        int(facts.get('memory_available_bytes', '0'))
        >= config.minimum_memory_available_bytes,
        'available memory is below the source-build gate',
    )
    support.require(facts.get('source_head') == config.source_commit, 'source drifted')
    support.require(facts.get('source_tag') == config.source_tag, 'source tag drifted')
    support.require(facts.get('source_dirty_files') == '0', 'source worktree is dirty')
    support.require(
        facts.get('source_version') == config.source_version, 'source version drifted'
    )
    for index, digest in enumerate(config.source_hashes.values()):
        support.require(
            facts.get(f'source_hash_{index}') == digest,
            f'source input hash {index} drifted',
        )
    support.require(facts.get('lock_metadata') == '700:0:0', 'lock metadata drifted')
    support.require(facts.get('lock_files') == '6', 'lock file count drifted')
    support.require(facts.get('wheelhouse_files') == '152', 'wheel count drifted')
    support.require(
        facts.get('lock_archive_count') == '152', 'lock archive count drifted'
    )
    support.require(
        facts.get('lock_package_count') == '150', 'lock package count drifted'
    )
    support.require(
        facts.get('lock_source_commit') == config.source_commit,
        'locked source commit drifted',
    )
    support.require(
        facts.get('lock_triton_commit') == config.triton_commit,
        'locked Triton commit drifted',
    )
    support.require(
        facts.get('lock_base_image_id') == config.base_image_id,
        'locked base image ID drifted',
    )
    support.require(
        facts.get('lock_torch_version') == '2.11.0+das.opt1.dtk2604.2608241728.gfb4aa7',
        'locked Torch version drifted',
    )
    support.require(
        facts.get('lock_triton_version')
        == '3.6.0+das185.dtk2604.torch2100.2608131719.gb796b1',
        'locked Triton version drifted',
    )
    for name in (
        config.remote_build.name,
        config.remote_build_temp.name,
        config.remote_run_root.name,
    ):
        support.require(
            facts.get(f'reserved_{name}') == 'unused', f'{name} is occupied'
        )
    support.require(facts.get('cache_metadata') == '710:0:0', 'cache drifted')
    support.require(facts.get('target_processes') == '0', 'build processes exist')
    support.require(
        facts.get('target_main_containers') == '0', 'main Docker has owned containers'
    )
    support.require(facts.get('triton_commit_http') == '200', 'Triton is unavailable')
    support.require(
        facts.get('triton_archive_http') == '200', 'Triton archive is unavailable'
    )
    support.require(
        facts.get('triton_llvm_archive_http') == '200',
        'Triton LLVM archive is unavailable',
    )
    support.require(
        facts.get('triton_llvm_archive_bytes') == str(config.triton_llvm_archive_bytes),
        'Triton LLVM archive size drifted',
    )
    support.require(
        facts.get('triton_kernels_commit_http') == '200',
        'triton_kernels commit is unavailable',
    )
    support.require(
        facts.get('triton_kernels_archive_http') == '200',
        'triton_kernels archive is unavailable',
    )
    for tool in (
        'bash',
        'cat',
        'curl',
        'docker',
        'dockerd',
        'file',
        'find',
        'findmnt',
        'git',
        'grep',
        'gzip',
        'patch',
        'python3',
        'readelf',
        'readlink',
        'sha256sum',
        'stat',
        'sort',
        'tar',
        'timeout',
        'xargs',
    ):
        support.require(facts.get(f'tool_{tool}') == 'present', f'{tool} is missing')
    support.require(
        facts.get('accelerator_gate') == 'not-required-build-has-zero-device-mappings',
        'zero-device contract drifted',
    )


def run_preflight(expected_head: str, evidence_path: Path) -> int:
    """Validate the final offline build prerequisites and seal evidence."""
    config = Config()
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
                    path.name: support.sha256_file(path) for path in config.tool_files()
                },
            },
        )

        failed_step = 'plan'
        plan = build_plan.plan_value(config)
        plan['dockerd_argv'] = build_plan.isolated_dockerd_command(config)
        plan['build_argv'] = build_plan.build_command(config)
        plan['build_command'] = shlex.join(plan['build_argv'])
        dockerfile = build_plan.dockerfile(config)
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
                    'application': 'late-layer-python-source-replacement',
                }
            ],
            'attention overlay plan drifted',
        )
        for forbidden in ('--device', '/dev/kfd', '/dev/dri'):
            support.require(
                forbidden not in dockerfile, f'Dockerfile contains {forbidden}'
            )
        support.require(
            'PIP_NO_INDEX=1' in dockerfile, 'Dockerfile permits package network'
        )
        evidence.json('build-plan.json', plan)
        evidence.text('Dockerfile.review', dockerfile)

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
        baseline = support.remote(
            config,
            '''set -o errexit -o nounset -o pipefail
printf '[containers]\n'
docker ps -a --no-trunc --format '{{json .}}' | sort
printf '[images]\n'
docker image ls --no-trunc --digests --format '{{json .}}' | sort
''',
            timeout=120,
        )
        evidence.text('main-docker-baseline.stderr', baseline.stderr)
        support.require(baseline.returncode == 0, 'main Docker snapshot failed')
        evidence.text(
            'main-docker-baseline.stdout',
            support.canonicalize_docker_snapshot(baseline.stdout),
        )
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
