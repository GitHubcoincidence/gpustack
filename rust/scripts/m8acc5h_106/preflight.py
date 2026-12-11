#!/usr/bin/env python3
"""Read-only preflight for the Hygon M8-ACC.5H managed vLLM gate."""

import argparse
import json
import re
from pathlib import Path
from typing import Dict

from config import Config
import support


def git_text(config: Config, *arguments: str) -> str:
    """Read one Git value from the frozen 106 working tree."""
    result = support.run(['git', *arguments], cwd=config.repo)
    support.require(result.returncode == 0, f'git command failed: {arguments}')
    return result.stdout.strip()


def parse_key_values(value: str) -> Dict[str, str]:
    """Parse the constrained key=value output emitted by the remote probe."""
    parsed: Dict[str, str] = {}
    for line in value.splitlines():
        if '=' not in line:
            continue
        key, item = line.split('=', 1)
        support.require(key and key not in parsed, f'duplicate remote fact: {key}')
        parsed[key] = item
    return parsed


def run_preflight(expected_head: str, evidence_path: Path) -> int:
    """Validate every read-only prerequisite and seal the resulting evidence."""
    config = Config()
    evidence = support.Evidence(evidence_path)
    status = 'STOP'
    failed_step = 'initialization'
    exit_code = 1
    ssh_master_opened = False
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
            'origin tracking reference drifted',
        )
        support.require(
            git_text(config, 'status', '--porcelain') == '', 'worktree is dirty'
        )
        ancestry = support.run(
            [
                'git',
                'merge-base',
                '--is-ancestor',
                config.product_commit,
                expected_head,
            ],
            cwd=config.repo,
        )
        support.require(ancestry.returncode == 0, 'product commit is not an ancestor')
        evidence.json(
            'source.json',
            {
                'head': expected_head,
                'product_commit': config.product_commit,
                'cargo_lock_sha256': support.sha256_file(
                    config.repo / 'rust/Cargo.lock'
                ),
            },
        )
        for name, command, timeout in (
            ('rustfmt', ['cargo', 'fmt', '--all', '--check'], 120),
            (
                'workspace-check',
                ['cargo', 'check', '--workspace', '--locked', '--offline'],
                900,
            ),
            (
                'worker-build',
                [
                    'cargo',
                    'build',
                    '--release',
                    '--package',
                    'gpustack-cli',
                    '--bin',
                    'gpustack-rs',
                    '--locked',
                    '--offline',
                ],
                900,
            ),
        ):
            result = evidence.command(
                name, command, cwd=config.repo / 'rust', timeout=timeout
            )
            support.require(result.returncode == 0, f'{name} failed')
        version = evidence.command(
            'worker-version',
            [str(config.binary), '--output', 'json', 'version'],
            cwd=config.repo,
        )
        support.require(version.returncode == 0, 'Worker version query failed')
        version_value = json.loads(version.stdout)
        support.require(
            version_value.get('git_commit') == expected_head[:12],
            'Worker binary commit drifted',
        )
        evidence.json(
            'binary.json',
            {
                'path': str(config.binary),
                'sha256': support.sha256_file(config.binary),
                'version': version_value,
            },
        )
        ldd = evidence.command('worker-ldd', ['ldd', str(config.binary)])
        support.require(ldd.returncode == 0, 'Worker dynamic dependency query failed')

        failed_step = 'credentials_and_server'
        support.private_file(config.api_key_file)
        support.private_file(config.ssh_key_file)
        server_health = support.run(
            [
                'curl',
                '--silent',
                '--show-error',
                '--max-time',
                '10',
                config.server_url + 'healthz',
            ]
        )
        support.require(
            server_health.returncode == 0 and server_health.stdout.strip() == '"ok"',
            'Server health failed',
        )
        for resource in ('clusters', 'workers', 'models'):
            code, value = support.api_json(
                'GET', f'{config.server_url}v2/{resource}?page=-1', config.api_key_file
            )
            support.require(code == 200, f'{resource} list returned HTTP {code}')
            items = support.resource_items(value)
            forbidden_names = {
                config.cluster_name,
                config.worker_name,
                config.model_name,
            }
            support.require(
                not any(item.get('name') in forbidden_names for item in items),
                f'target identity already exists in {resource}',
            )
            evidence.json(f'{resource}.json', value)

        failed_step = 'remote_host'
        support.ensure_ssh_master(config, evidence, 'preflight-ssh-master')
        ssh_master_opened = True
        image_digest = config.runner_image.split(':', 1)[1]
        remote_script = f'''set -o errexit -o nounset -o pipefail
printf 'hostname=%s\\n' "$(hostname)"
printf 'architecture=%s\\n' "$(uname -m)"
printf 'server_health=%s\\n' "$(curl --silent --show-error --max-time 10 --unix-socket {config.remote_server_socket} --output /dev/null --write-out '%{{http_code}}' http://localhost/healthz)"
python3 - <<'PY'
import os
import stat

path = {str(config.remote_server_socket)!r}
info = os.lstat(path)
kind = 'socket' if stat.S_ISSOCK(info.st_mode) else 'other'
print(f'server_socket_metadata={{kind}}:{{stat.S_IMODE(info.st_mode):o}}:{{info.st_uid}}:{{info.st_nlink}}')
{support.UNIX_LISTENER_COUNTER}
with open('/proc/net/unix', encoding='utf-8') as stream:
    listeners = count_unix_listeners(stream, path)
print(f'server_socket_listeners={{listeners}}')
PY
printf 'docker_version=%s\\n' "$(docker version --format '{{{{.Server.Version}}}}')"
printf 'docker_root=%s\\n' "$(docker info --format '{{{{.DockerRootDir}}}}')"
printf 'docker_storage=%s\\n' "$(docker info --format '{{{{.Driver}}}}')"
printf 'glibc_version=%s\\n' "$(getconf GNU_LIBC_VERSION)"
printf 'data_available_bytes=%s\\n' "$(df -B1 --output=avail /data | tail -n 1 | tr -d ' ')"
test -d {config.runner_artifact_root} && test ! -L {config.runner_artifact_root}
test "$(readlink -f {config.runner_artifact_root})" = {config.runner_artifact_root}
printf 'artifact_manifest_sha256=%s\\n' "$(sha256sum {config.runner_artifact_manifest} | cut -d' ' -f1)"
python3 - {config.runner_artifact_root}/image-inspect.json <<'PY'
import json
import sys

value = json.load(open(sys.argv[1], encoding='utf-8'))[0]
print('runner_id=' + value['Id'])
print('runner_architecture=' + value['Architecture'])
print('runner_os=' + value['Os'])
print('runner_size_bytes=' + str(value['Size']))
print('runner_tags=' + ','.join(value.get('RepoTags') or []))
PY
for tool in bash curl docker dockerd find python3 readlink sha256sum ss stat; do
  if command -v "$tool" >/dev/null 2>&1; then
    printf 'tool_%s=present\\n' "$tool"
  else
    printf 'tool_%s=missing\\n' "$tool"
  fi
done
for port in {config.worker_port} {config.metrics_port}; do
  if ss -lnt "sport = :$port" | tail -n +2 | grep -q .; then
    printf 'port_%s=busy\\n' "$port"
  else
    printf 'port_%s=free\\n' "$port"
  fi
done
printf 'server_tcp_listeners=%s\\n' "$(ss -lnt "sport = :{config.remote_server_port}" | tail -n +2 | wc -l)"
for path in {config.remote_root} {config.remote_run_root} {config.remote_evidence}; do
  if [ -e "$path" ] || [ -L "$path" ]; then
    printf 'path_%s=exists\\n' "$(printf '%s' "$path" | sha256sum | cut -d' ' -f1)"
  else
    printf 'path_%s=unused\\n' "$(printf '%s' "$path" | sha256sum | cut -d' ' -f1)"
  fi
done
printf 'target_processes=%s\\n' "$(pgrep -af '[g]pustack-rs|[d]ockerd.*m8acc5h|[l]oopback_proxy.py' | wc -l)"
printf 'target_containers=%s\\n' "$(docker ps -aq --filter 'label=io.gpustack.m8acc5h-run-id' | wc -l)"
printf 'cache_dockerd_processes=%s\\n' "$(pgrep -af '[d]ockerd.*dtk26.04-z100l-source-build/docker-data' | wc -l)"
printf 'cache_mounts=%s\\n' "$(awk -v p='{config.remote_docker_data}' '$5 == p || index($5, p "/") == 1 {{ count++ }} END {{ print count + 0 }}' /proc/self/mountinfo)"
python3 - <<'PY'
import stat
from pathlib import Path

cache = Path({str(config.remote_docker_cache)!r})
info = cache.lstat()
safe = (
    stat.S_ISDIR(info.st_mode)
    and not cache.is_symlink()
    and cache.resolve() == cache
    and info.st_uid == 0
    and not stat.S_IMODE(info.st_mode) & 0o022
)
print('docker_cache_state=present')
print(f'docker_cache_safe={{str(safe).lower()}}')
PY
test -d {config.remote_docker_data} && test ! -L {config.remote_docker_data}
cache_image_config={config.remote_docker_data}/image/overlay2/imagedb/content/sha256/{image_digest}
test -f "$cache_image_config" && test ! -L "$cache_image_config"
printf 'cache_image_config_sha256=%s\\n' "$(sha256sum "$cache_image_config" | cut -d' ' -f1)"
'''
        remote_facts = support.remote(config, remote_script, timeout=120)
        evidence.text('remote-facts.stdout', remote_facts.stdout)
        evidence.text('remote-facts.stderr', remote_facts.stderr)
        support.require(remote_facts.returncode == 0, 'remote host probe failed')
        facts = parse_key_values(remote_facts.stdout)
        support.require(
            facts.get('hostname') == config.hygon_hostname, 'Hygon hostname drifted'
        )
        support.require(
            facts.get('architecture') == 'x86_64', 'Hygon architecture drifted'
        )
        support.require(
            facts.get('server_health') == '200', 'Hygon cannot reach Rust Server'
        )
        support.require(
            facts.get('docker_version') == '25.0.3', 'Docker version drifted'
        )
        support.require(
            facts.get('docker_root') == '/var/lib/docker', 'main Docker root drifted'
        )
        support.require(
            facts.get('docker_storage') == 'overlay2',
            'Docker storage driver drifted',
        )
        support.require(
            facts.get('glibc_version') == 'glibc 2.38', 'Hygon glibc drifted'
        )
        for tool in (
            'bash',
            'curl',
            'docker',
            'dockerd',
            'find',
            'python3',
            'readlink',
            'sha256sum',
            'ss',
            'stat',
        ):
            support.require(
                facts.get(f'tool_{tool}') == 'present',
                f'Hygon tool is missing: {tool}',
            )
        support.require(
            int(facts.get('data_available_bytes', '0'))
            >= config.minimum_data_available_bytes,
            '/data free space is below the managed gate minimum',
        )
        support.require(
            facts.get(f'port_{config.worker_port}') == 'free', 'Worker port is occupied'
        )
        support.require(
            facts.get(f'port_{config.metrics_port}') == 'free',
            'metrics port is occupied',
        )
        support.require(
            facts.get('server_socket_metadata') == 'socket:600:0:1',
            'reverse Server socket metadata drifted',
        )
        support.require(
            facts.get('server_socket_listeners') == '1',
            'reverse Server socket is unavailable',
        )
        support.require(
            facts.get('server_tcp_listeners') == '0',
            'reverse Server tunnel exposed a TCP listener',
        )
        support.require(
            facts.get('target_processes') == '0', 'target process already exists'
        )
        support.require(
            facts.get('target_containers') == '0', 'target container already exists'
        )
        support.require(
            facts.get('docker_cache_state') == 'present',
            'accepted Runner cache is unavailable',
        )
        support.require(
            facts.get('docker_cache_safe') == 'true',
            'persistent Docker cache identity drifted',
        )
        support.require(
            facts.get('cache_dockerd_processes') == '0',
            'accepted Runner cache is already in use',
        )
        support.require(
            facts.get('cache_mounts') == '0',
            'accepted Runner cache has active mounts',
        )
        support.require(
            facts.get('cache_image_config_sha256') == image_digest,
            'cached Runner image config drifted',
        )
        support.require(
            facts.get('artifact_manifest_sha256')
            == config.runner_artifact_manifest_sha256,
            'Runner artifact manifest drifted',
        )
        support.require(
            facts.get('runner_id') == config.runner_image, 'Runner ID drifted'
        )
        support.require(
            facts.get('runner_architecture') == 'amd64'
            and facts.get('runner_os') == 'linux',
            'Runner platform drifted',
        )
        support.require(
            facts.get('runner_size_bytes') == str(config.runner_size_bytes),
            'Runner expanded size drifted',
        )
        support.require(
            config.runner_tag in facts.get('runner_tags', '').split(','),
            'Runner tag drifted',
        )
        support.require(
            sum(
                value == 'unused'
                for key, value in facts.items()
                if key.startswith('path_')
            )
            == 3,
            'one or more reserved remote paths are occupied',
        )
        evidence.json('remote-facts.json', facts)
        docker_baseline = support.remote(
            config,
            '''set -o errexit -o nounset -o pipefail
printf '[containers]\n'
docker ps -a --no-trunc --format '{{json .}}' | sort
printf '[images]\n'
docker image ls --no-trunc --digests --format '{{json .}}' | sort
''',
            timeout=120,
        )
        evidence.text('main-docker-baseline.stderr', docker_baseline.stderr)
        support.require(docker_baseline.returncode == 0, 'main Docker baseline failed')
        evidence.text(
            'main-docker-baseline.stdout',
            support.canonicalize_docker_snapshot(docker_baseline.stdout),
        )

        failed_step = 'accelerator'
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
        remote_hashes = support.remote(
            config,
            f'''set -o errexit -o nounset -o pipefail
model={config.model_path}
printf 'total_bytes=%s\\n' "$(du -sb "$model" | awk '{{print $1}}')"
printf 'file_count=%s\\n' "$(find "$model" -maxdepth 1 -type f | wc -l)"
find "$model" -maxdepth 1 -type f -print0 | sort -z | xargs -0 sha256sum
''',
            timeout=600,
        )
        evidence.text('model-hashes.stdout', remote_hashes.stdout)
        evidence.text('model-hashes.stderr', remote_hashes.stderr)
        support.require(remote_hashes.returncode == 0, 'remote model hashing failed')
        lines = remote_hashes.stdout.splitlines()
        support.require(
            f'total_bytes={config.model_total_bytes}' in lines,
            'model byte count drifted',
        )
        support.require(
            f'file_count={config.model_file_count}' in lines, 'model file count drifted'
        )
        actual_manifest: Dict[str, str] = {}
        for line in lines:
            if '  ' not in line or not re.match(r'^[0-9a-f]{64}  ', line):
                continue
            digest, path = line.split('  ', 1)
            actual_manifest[Path(path).name] = digest
        support.require(actual_manifest == expected_manifest, 'model manifest drifted')
        metadata = json.loads(config.model_metadata.read_text(encoding='utf-8'))
        support.require(
            metadata.get('weight_sha256') == config.model_weight_sha256,
            'model metadata drifted',
        )

        failed_step = 'runner_identity'
        evidence.json(
            'runner-identity.json',
            {
                'artifact_manifest_sha256': facts['artifact_manifest_sha256'],
                'image_id': facts['runner_id'],
                'tag': config.runner_tag,
                'size_bytes': int(facts['runner_size_bytes']),
                'source': 'verified persistent isolated Docker cache',
            },
        )

        status = 'PASS'
        failed_step = 'none'
        exit_code = 0
    except Exception as error:
        evidence.text('failure.txt', f'{type(error).__name__}: {error}\n')
    finally:
        if ssh_master_opened:
            try:
                support.close_ssh_master(config, evidence, 'preflight-ssh-master-close')
            except Exception as error:
                status = 'STOP'
                exit_code = 1
                failed_step = 'ssh_master_close'
                evidence.text(
                    'ssh-master-close-failure.txt',
                    f'{type(error).__name__}: {error}\n',
                )
        evidence.text(
            'result.txt',
            f'status={status}\n'
            'stage=M8-ACC.5H-Z100L-numpy1-segstride1-managed-read-only-preflight\n'
            f'failed_step={failed_step}\nexpected_head={expected_head}\n',
        )
        manifest_sha = evidence.seal()
        print(f'preflight_status={status}')
        print(f'evidence={evidence.path}')
        print(f'manifest_sha256={manifest_sha}')
    return exit_code


def main() -> None:
    """Parse the exact source/evidence identities and run the preflight."""
    parser = argparse.ArgumentParser()
    parser.add_argument('--expected-head', required=True)
    parser.add_argument('--evidence', required=True, type=Path)
    arguments = parser.parse_args()
    raise SystemExit(run_preflight(arguments.expected_head, arguments.evidence))


if __name__ == '__main__':
    main()
