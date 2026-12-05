#!/usr/bin/env python3
"""Read-only preflight for the Z100L Runner compatibility diagnostic."""

import argparse
import json
import re
from pathlib import Path
from typing import Dict

from config import Config
import support


def git_text(config: Config, *arguments: str) -> str:
    """Read one Git value from the 106 working tree."""
    result = support.run(['git', *arguments], cwd=config.repo)
    support.require(result.returncode == 0, f'git command failed: {arguments}')
    return result.stdout.strip()


def record_command(
    evidence: support.Evidence,
    name: str,
    arguments: list[str],
    cwd: Path,
    timeout: int,
) -> None:
    """Run one local quality command and store its complete result."""
    result = support.run(arguments, cwd=cwd, timeout=timeout)
    evidence.text(f'{name}.stdout', result.stdout)
    evidence.text(f'{name}.stderr', result.stderr)
    evidence.text(f'{name}.exit', f'{result.returncode}\n')
    support.require(result.returncode == 0, f'{name} failed')


def remote_script(config: Config) -> str:
    """Build the read-only remote inventory program."""
    reserved = [
        config.remote_root,
        config.remote_run_root,
    ]
    paths = ' '.join(str(path) for path in reserved)
    devices = ' '.join(str(path) for path in config.device_paths)
    denied = ' '.join(str(path) for path in config.denied_device_paths)
    return f'''set -o errexit -o nounset -o pipefail
printf 'hostname=%s\n' "$(hostname)"
printf 'architecture=%s\n' "$(uname -m)"
printf 'data_available_bytes=%s\n' "$(df -B1 --output=avail /data | tail -n 1 | tr -d ' ')"
printf 'docker_version=%s\n' "$(docker version --format '{{{{.Server.Version}}}}')"
printf 'source_image_id=%s\n' "$(docker image inspect {config.base_image_tag} --format '{{{{.Id}}}}')"
printf 'source_image_size=%s\n' "$(docker image inspect {config.base_image_id} --format '{{{{.Size}}}}')"
printf 'source_image_digest=%s\n' "$(docker image inspect {config.base_image_id} --format '{{{{json .RepoDigests}}}}')"
docker manifest inspect {config.base_image_digest} >/dev/null
printf 'registry_manifest=available\n'
printf 'wheel_sha256=%s\n' "$(sha256sum {config.triton_wheel} | cut -d' ' -f1)"
printf 'sitecustomize_sha256=%s\n' "$(sha256sum {config.sitecustomize} | cut -d' ' -f1)"
printf 'model_total_bytes=%s\n' "$(du -sb {config.model_path} | awk '{{print $1}}')"
printf 'model_file_count=%s\n' "$(find {config.model_path} -maxdepth 1 -type f | wc -l)"
printf 'target_main_containers=%s\n' "$(docker ps -aq --filter label={config.owner_label}={config.owner_value} | wc -l)"
printf 'target_processes=%s\n' "$(pgrep -af '[d]ockerd.*z100l-d368|[v]llm.*{config.served_model_name}' | wc -l)"
printf 'target_port_listeners=%s\n' "$(ss -lnt 'sport = :{config.vllm_port}' | tail -n +2 | wc -l)"
for tool in bash curl docker dockerd find grep mountpoint python3 readlink sha256sum ss umount; do
  if command -v "$tool" >/dev/null 2>&1; then
    printf 'tool_%s=present\n' "$tool"
  else
    printf 'tool_%s=missing\n' "$tool"
  fi
done
for path in {paths}; do
  key="$(printf '%s' "$path" | sha256sum | cut -d' ' -f1)"
  if [ -e "$path" ] || [ -L "$path" ]; then
    printf 'reserved_%s=exists\n' "$key"
  else
    printf 'reserved_%s=unused\n' "$key"
  fi
done
if [ -e {config.remote_cache} ] || [ -L {config.remote_cache} ]; then
  test -d {config.remote_cache}
  test ! -L {config.remote_cache}
  test "$(readlink -f {config.remote_cache})" = {config.remote_cache}
  cache_meta="$(stat -c '%a:%u:%h' {config.remote_cache})"
  printf 'cache_state=present\n'
  printf 'cache_metadata=%s\n' "$cache_meta"
else
  printf 'cache_state=absent\n'
fi
for path in {devices} {denied}; do
  test -c "$path"
done
test -d {config.hyhal_path} && test ! -L {config.hyhal_path}
printf 'device_contract=present\n'
'''


def validate_remote_facts(config: Config, facts: Dict[str, str]) -> None:
    """Apply the frozen host, image, artifact, and isolation gates."""
    support.require(facts.get('hostname') == config.hygon_hostname, 'hostname drifted')
    support.require(facts.get('architecture') == 'x86_64', 'architecture drifted')
    support.require(
        int(facts.get('data_available_bytes', '0')) >= 80_000_000_000,
        '/data free space is below 80 GB',
    )
    support.require(
        facts.get('source_image_id') == config.base_image_id,
        'candidate base image ID drifted',
    )
    support.require(
        config.base_image_digest in facts.get('source_image_digest', ''),
        'candidate base image digest drifted',
    )
    support.require(
        facts.get('registry_manifest') == 'available',
        'candidate registry manifest is unavailable',
    )
    support.require(
        int(facts.get('source_image_size', '0')) >= 30_000_000_000,
        'candidate base image size is implausible',
    )
    support.require(
        facts.get('wheel_sha256') == config.triton_wheel_sha256,
        'Triton wheel drifted',
    )
    support.require(
        facts.get('sitecustomize_sha256') == config.sitecustomize_sha256,
        'sitecustomize patch drifted',
    )
    support.require(
        facts.get('model_total_bytes') == str(config.model_total_bytes),
        'model byte count drifted',
    )
    support.require(
        facts.get('model_file_count') == str(config.model_file_count),
        'model file count drifted',
    )
    for fact in ('target_main_containers', 'target_processes', 'target_port_listeners'):
        support.require(facts.get(fact) == '0', f'{fact} is not zero')
    for tool in (
        'bash',
        'curl',
        'docker',
        'dockerd',
        'find',
        'mountpoint',
        'python3',
        'sha256sum',
        'ss',
        'umount',
    ):
        support.require(facts.get(f'tool_{tool}') == 'present', f'{tool} is missing')
    support.require(facts.get('device_contract') == 'present', 'device nodes drifted')
    reserved = [value for key, value in facts.items() if key.startswith('reserved_')]
    support.require(len(reserved) == 2, 'reserved path inventory is incomplete')
    support.require(
        all(value == 'unused' for value in reserved), 'reserved path exists'
    )
    support.require(
        facts.get('cache_state') in ('absent', 'present'), 'cache state is invalid'
    )
    if facts.get('cache_state') == 'present':
        support.require(
            facts.get('cache_metadata', '').startswith('710:0:'),
            'persistent cache metadata drifted',
        )


def run_preflight(expected_head: str, evidence_path: Path) -> int:
    """Validate read-only prerequisites and seal the evidence."""
    config = Config()
    evidence = support.Evidence(evidence_path)
    status = 'STOP'
    failed_step = 'initialization'
    exit_code = 1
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
        probe_hashes = {
            path.name: support.sha256_file(path) for path in config.probe_files()
        }
        evidence.json('source.json', {'head': expected_head, 'probes': probe_hashes})
        record_command(
            evidence,
            'python-compile',
            [
                'python3',
                '-m',
                'py_compile',
                *[str(path) for path in config.probe_files()],
            ],
            config.repo,
            60,
        )

        failed_step = 'credential'
        support.private_file(config.ssh_key_file)

        failed_step = 'remote_host'
        remote = support.remote(config, remote_script(config), timeout=180)
        evidence.text('remote-inventory.stdout', remote.stdout)
        evidence.text('remote-inventory.stderr', remote.stderr)
        support.require(remote.returncode == 0, 'remote inventory failed')
        facts = support.parse_key_values(remote.stdout)
        validate_remote_facts(config, facts)
        evidence.json('remote-facts.json', facts)
        docker_baseline = support.remote(
            config,
            '''set -o errexit -o nounset -o pipefail
printf '[containers]\n'
docker ps -aq --no-trunc | sort
printf '[images]\n'
docker image ls -q --no-trunc | sort -u
''',
            timeout=120,
        )
        evidence.text('main-docker-baseline.stdout', docker_baseline.stdout)
        evidence.text('main-docker-baseline.stderr', docker_baseline.stderr)
        support.require(docker_baseline.returncode == 0, 'main Docker baseline failed')

        failed_step = 'accelerators'
        smi = support.remote(config, '/opt/hyhal/bin/hy-smi\n', timeout=120)
        evidence.text('hy-smi.stdout', smi.stdout)
        evidence.text('hy-smi.stderr', smi.stderr)
        support.require(smi.returncode == 0, 'hy-smi failed')
        for index in (0, 1):
            pattern = rf'^{index}\s+.*\s0%\s+0\.0%\s+Normal\s*$'
            support.require(
                re.search(pattern, smi.stdout, re.MULTILINE) is not None,
                f'DCU{index} is not idle',
            )

        failed_step = 'model'
        expected_manifest = support.parse_manifest(config.model_manifest)
        model = support.remote(
            config,
            f'''set -o errexit -o nounset -o pipefail
find {config.model_path} -maxdepth 1 -type f -print0 | sort -z | xargs -0 sha256sum
''',
            timeout=600,
        )
        evidence.text('model-hashes.stdout', model.stdout)
        evidence.text('model-hashes.stderr', model.stderr)
        support.require(model.returncode == 0, 'model hashing failed')
        actual_manifest = {}
        for line in model.stdout.splitlines():
            if re.match(r'^[0-9a-f]{64}  ', line):
                digest, name = line.split('  ', 1)
                actual_manifest[Path(name).name] = digest
        support.require(actual_manifest == expected_manifest, 'model manifest drifted')

        status = 'PASS'
        failed_step = 'none'
        exit_code = 0
    except Exception as error:
        evidence.text('failure.txt', f'{type(error).__name__}: {error}\n')
    finally:
        evidence.text(
            'result.txt',
            f'status={status}\n'
            'stage=M8-ACC.5H-Z100L-read-only-preflight\n'
            f'failed_step={failed_step}\nexpected_head={expected_head}\n',
        )
        manifest_sha = evidence.seal()
        print(f'preflight_status={status}')
        print(f'evidence={evidence.path}')
        print(f'manifest_sha256={manifest_sha}')
    return exit_code


def main() -> None:
    """Parse the exact source and evidence identities."""
    parser = argparse.ArgumentParser()
    parser.add_argument('--expected-head', required=True)
    parser.add_argument('--evidence', required=True, type=Path)
    arguments = parser.parse_args()
    raise SystemExit(run_preflight(arguments.expected_head, arguments.evidence))


if __name__ == '__main__':
    main()
