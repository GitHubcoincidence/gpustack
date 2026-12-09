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
    image_digest = config.image_id.split(':', 1)[1]
    return f'''set -o errexit -o nounset -o pipefail
printf 'hostname=%s\n' "$(hostname)"
printf 'architecture=%s\n' "$(uname -m)"
printf 'data_available_bytes=%s\n' "$(df -B1 --output=avail /data | tail -n 1 | tr -d ' ')"
printf 'docker_version=%s\n' "$(docker version --format '{{{{.Server.Version}}}}')"
test -d {config.artifact_root} && test ! -L {config.artifact_root}
test "$(readlink -f {config.artifact_root})" = {config.artifact_root}
test -f {config.image_archive} && test ! -L {config.image_archive}
test -f {config.artifact_manifest} && test ! -L {config.artifact_manifest}
test "$(cat {config.artifact_root}/.complete)" = complete
(cd {config.artifact_root} && sha256sum -c artifact-files.sha256 >&2)
archive_sha="$(sha256sum {config.image_archive} | cut -d' ' -f1)"
grep -Fqx "$archive_sha  image.tar.gz" {config.artifact_manifest}
printf 'artifact_metadata=%s\n' "$(stat -c '%a:%u:%h' {config.artifact_root})"
printf 'archive_bytes=%s\n' "$(stat -c '%s' {config.image_archive})"
printf 'archive_sha256=%s\n' "$archive_sha"
printf 'artifact_manifest_sha256=%s\n' "$(sha256sum {config.artifact_manifest} | cut -d' ' -f1)"
python3 - {config.artifact_root}/image-inspect.json <<'PY'
import json
import sys

value = json.load(open(sys.argv[1], encoding='utf-8'))[0]
print('image_id=' + value['Id'])
print('image_architecture=' + value['Architecture'])
print('image_os=' + value['Os'])
print('image_size_bytes=' + str(value['Size']))
print('image_tags=' + ','.join(value.get('RepoTags') or []))
PY
printf 'model_total_bytes=%s\n' "$(du -sb {config.model_path} | awk '{{print $1}}')"
printf 'model_file_count=%s\n' "$(find {config.model_path} -maxdepth 1 -type f | wc -l)"
printf 'target_main_containers=%s\n' "$(docker ps -aq --filter label={config.owner_label}={config.owner_value} | wc -l)"
printf 'target_processes=%s\n' "$(pgrep -af '[d]ockerd.*z100l-source-diagnostic|[v]llm.*{config.served_model_name}' | wc -l)"
printf 'target_port_listeners=%s\n' "$(ss -lnt 'sport = :{config.vllm_port}' | tail -n +2 | wc -l)"
printf 'cache_dockerd_processes=%s\n' "$(pgrep -af '[d]ockerd.*dtk26.04-z100l-source-build/docker-data' | wc -l)"
printf 'cache_mounts=%s\n' "$(awk -v p='{config.remote_docker_data}' '$5 == p || index($5, p "/") == 1 {{ count++ }} END {{ print count + 0 }}' /proc/self/mountinfo)"
for tool in bash curl docker dockerd find grep gzip mountpoint python3 readlink sha256sum ss stat umount; do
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
test -d {config.remote_cache} && test ! -L {config.remote_cache}
test "$(readlink -f {config.remote_cache})" = {config.remote_cache}
test -d {config.remote_docker_data} && test ! -L {config.remote_docker_data}
cache_image_config={config.remote_docker_data}/image/overlay2/imagedb/content/sha256/{image_digest}
test -f "$cache_image_config" && test ! -L "$cache_image_config"
test "$(sha256sum "$cache_image_config" | cut -d' ' -f1)" = {image_digest}
printf 'cache_state=present\n'
printf 'cache_metadata=%s\n' "$(stat -c '%a:%u:%h' {config.remote_cache})"
printf 'cache_image_config_sha256=%s\n' "$(sha256sum "$cache_image_config" | cut -d' ' -f1)"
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
        int(facts.get('data_available_bytes', '0'))
        >= config.minimum_data_available_bytes,
        '/data free space is below the diagnostic floor',
    )
    support.require(
        facts.get('artifact_metadata', '').startswith('700:0:'),
        'artifact metadata drifted',
    )
    support.require(
        facts.get('archive_bytes') == str(config.image_archive_bytes),
        'candidate archive size drifted',
    )
    support.require(
        facts.get('archive_sha256') == config.image_archive_sha256,
        'candidate archive digest drifted',
    )
    support.require(
        facts.get('artifact_manifest_sha256') == config.artifact_manifest_sha256,
        'artifact manifest drifted',
    )
    support.require(
        facts.get('image_id') == config.image_id, 'candidate image ID drifted'
    )
    support.require(
        facts.get('image_architecture') == 'amd64',
        'candidate architecture drifted',
    )
    support.require(
        facts.get('image_os') == 'linux', 'candidate operating system drifted'
    )
    support.require(
        facts.get('image_size_bytes') == str(config.image_size_bytes),
        'candidate expanded size drifted',
    )
    support.require(
        config.image_tag in facts.get('image_tags', '').split(','),
        'candidate image tag drifted',
    )
    support.require(
        facts.get('model_total_bytes') == str(config.model_total_bytes),
        'model byte count drifted',
    )
    support.require(
        facts.get('model_file_count') == str(config.model_file_count),
        'model file count drifted',
    )
    for fact in (
        'target_main_containers',
        'target_processes',
        'target_port_listeners',
        'cache_dockerd_processes',
        'cache_mounts',
    ):
        support.require(facts.get(fact) == '0', f'{fact} is not zero')
    for tool in (
        'bash',
        'curl',
        'docker',
        'dockerd',
        'find',
        'grep',
        'gzip',
        'mountpoint',
        'python3',
        'readlink',
        'sha256sum',
        'ss',
        'stat',
        'umount',
    ):
        support.require(facts.get(f'tool_{tool}') == 'present', f'{tool} is missing')
    support.require(facts.get('device_contract') == 'present', 'device nodes drifted')
    reserved = [value for key, value in facts.items() if key.startswith('reserved_')]
    support.require(len(reserved) == 2, 'reserved path inventory is incomplete')
    support.require(
        all(value == 'unused' for value in reserved), 'reserved path exists'
    )
    support.require(facts.get('cache_state') == 'present', 'cache is unavailable')
    support.require(
        facts.get('cache_metadata', '').startswith('710:0:'),
        'persistent cache metadata drifted',
    )
    support.require(
        facts.get('cache_image_config_sha256') == config.image_id.split(':', 1)[1],
        'cached image config drifted',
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
            'stage=M8-ACC.5H-Z100L-gfx906-runner-diagnostic-preflight\n'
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
