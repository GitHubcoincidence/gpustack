#!/usr/bin/env python3
"""Read-only preflight for the Z100L gfx906 source build."""

import argparse
import json
from pathlib import Path
from typing import Dict

import build_plan
from config import Config
import support


def git_text(config: Config, *arguments: str) -> str:
    """Read one Git value from the 106 working tree."""
    result = support.run(['git', *arguments], cwd=config.repo)
    support.require(result.returncode == 0, f'git command failed: {arguments}')
    return result.stdout.strip()


def remote_script(config: Config) -> str:
    """Build the read-only Hygon inventory program."""
    source_hashes = []
    for index, (name, digest) in enumerate(config.source_hashes.items()):
        source_hashes.append(
            f'test "$(sha256sum {shlex_quote(str(config.source_root / name))} '
            f'| cut -d\' \' -f1)" = "{digest}"\n'
            f'printf \'source_hash_{index}={digest}\\n\''
        )
    source_hash_script = '\n'.join(source_hashes)
    reserved = [config.remote_root, config.remote_run_root]
    reserved_script = '\n'.join(
        f'''if [ -e {shlex_quote(str(path))} ] || [ -L {shlex_quote(str(path))} ]; then
  printf 'reserved_{index}=exists\\n'
else
  printf 'reserved_{index}=unused\\n'
fi'''
        for index, path in enumerate(reserved)
    )
    curl_head = (
        'curl --head --location --silent --show-error '
        '--connect-timeout 30 --max-time 180 --retry 2 '
        '--retry-all-errors --retry-delay 5'
    )
    return f'''set -o errexit -o nounset -o pipefail
printf 'hostname=%s\n' "$(hostname)"
printf 'architecture=%s\n' "$(uname -m)"
printf 'data_available_bytes=%s\n' "$(df -B1 --output=avail /data | tail -n 1 | tr -d ' ')"
printf 'memory_available_bytes=%s\n' "$(awk '/^MemAvailable:/ {{print $2 * 1024}}' /proc/meminfo)"
printf 'source_head=%s\n' "$(git -C {shlex_quote(str(config.source_root))} rev-parse HEAD)"
printf 'source_tag=%s\n' "$(git -C {shlex_quote(str(config.source_root))} describe --tags --exact-match HEAD)"
printf 'source_dirty_files=%s\n' "$(git -C {shlex_quote(str(config.source_root))} status --porcelain | wc -l)"
printf 'source_version=%s\n' "$(tr -d '\\r\\n' < {shlex_quote(str(config.source_root / 'vllm/VERSION'))})"
{source_hash_script}
timeout 300 docker manifest inspect --verbose {shlex_quote(config.base_image_digest)} | python3 -c 'import base64,json,sys; outer=json.load(sys.stdin); descriptor=outer["Descriptor"]; manifest=json.loads(base64.b64decode(outer["Raw"])); print("registry_digest="+descriptor["digest"]); print("registry_architecture="+descriptor["platform"]["architecture"]); print("registry_os="+descriptor["platform"]["os"]); print("registry_config_digest="+manifest["config"]["digest"]); print("registry_layers="+str(len(manifest["layers"]))); print("registry_compressed_bytes="+str(sum(layer["size"] for layer in manifest["layers"])))'
printf 'torch_wheel_http=%s\n' "$({curl_head} --output /dev/null --write-out '%{{http_code}}' {shlex_quote(config.torch_wheel_url)})"
printf 'torch_wheel_bytes=%s\n' "$({curl_head} {shlex_quote(config.torch_wheel_url)} | tr -d '\\r' | awk 'tolower($1)==\"content-length:\" {{value=$2}} END {{print value}}')"
printf 'vendor_triton_wheel_http=%s\n' "$({curl_head} --output /dev/null --write-out '%{{http_code}}' {shlex_quote(config.vendor_triton_wheel_url)})"
printf 'vendor_triton_wheel_bytes=%s\n' "$({curl_head} {shlex_quote(config.vendor_triton_wheel_url)} | tr -d '\\r' | awk 'tolower($1)==\"content-length:\" {{value=$2}} END {{print value}}')"
printf 'triton_commit_http=%s\n' "$({curl_head} --output /dev/null --write-out '%{{http_code}}' https://github.com/triton-lang/triton/commit/{config.triton_commit})"
printf 'target_processes=%s\n' "$(pgrep -af '[d]ockerd.*z100l-source-build|[s]etup.py build_ext.*gfx906|[t]riton-gfx906-src' | wc -l)"
printf 'target_main_containers=%s\n' "$(docker ps -aq --filter label={config.owner_label}={config.owner_value} | wc -l)"
{reserved_script}
if [ -e {shlex_quote(str(config.remote_cache))} ] || [ -L {shlex_quote(str(config.remote_cache))} ]; then
  test -d {shlex_quote(str(config.remote_cache))}
  test ! -L {shlex_quote(str(config.remote_cache))}
  test "$(readlink -f {shlex_quote(str(config.remote_cache))})" = {shlex_quote(str(config.remote_cache))}
  printf 'cache_state=present\n'
  printf 'cache_metadata=%s\n' "$(stat -c '%a:%u:%h' {shlex_quote(str(config.remote_cache))})"
else
  printf 'cache_state=absent\n'
fi
for tool in bash curl docker dockerd find git python3 readlink sha256sum stat tar timeout; do
  if command -v "$tool" >/dev/null 2>&1; then
    printf 'tool_%s=present\n' "$tool"
  else
    printf 'tool_%s=missing\n' "$tool"
  fi
done
printf 'accelerator_gate=not-required-build-has-zero-device-mappings\n'
'''


def shlex_quote(value: str) -> str:
    """Quote one value for the generated fixed Bash program."""
    import shlex

    return shlex.quote(value)


def validate_remote_facts(config: Config, facts: Dict[str, str]) -> None:
    """Apply the frozen host, source, image, and isolation gates."""
    support.require(facts.get('hostname') == config.hygon_hostname, 'hostname drifted')
    support.require(facts.get('architecture') == 'x86_64', 'architecture drifted')
    available_bytes = int(facts.get('data_available_bytes', '0'))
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
    support.require(
        facts.get('registry_digest') == config.base_image_digest.rsplit('@', 1)[1],
        'base image digest drifted',
    )
    support.require(
        facts.get('registry_config_digest') == config.base_image_id,
        'base image config drifted',
    )
    support.require(
        facts.get('registry_architecture') == 'amd64', 'base architecture drifted'
    )
    support.require(facts.get('registry_os') == 'linux', 'base OS drifted')
    support.require(
        facts.get('registry_layers') == str(config.base_image_layers),
        'base layer count drifted',
    )
    support.require(
        facts.get('registry_compressed_bytes')
        == str(config.base_image_compressed_bytes),
        'base compressed size drifted',
    )
    for fact in (
        'torch_wheel_http',
        'vendor_triton_wheel_http',
        'triton_commit_http',
    ):
        support.require(facts.get(fact) == '200', f'{fact} is not 200')
    support.require(
        facts.get('torch_wheel_bytes') == str(config.torch_wheel_bytes),
        'Torch wheel size drifted',
    )
    support.require(
        facts.get('vendor_triton_wheel_bytes')
        == str(config.vendor_triton_wheel_bytes),
        'vendor Triton wheel size drifted',
    )
    for fact in ('target_processes', 'target_main_containers'):
        support.require(facts.get(fact) == '0', f'{fact} is not zero')
    for index in range(2):
        support.require(
            facts.get(f'reserved_{index}') == 'unused',
            f'reserved path {index} is occupied',
        )
    support.require(
        facts.get('cache_state') in ('absent', 'present'),
        'cache state is invalid',
    )
    if facts.get('cache_state') == 'present':
        support.require(
            facts.get('cache_metadata', '').startswith('710:0:'),
            'persistent cache metadata drifted',
        )
        support.require(
            available_bytes >= config.minimum_post_lock_available_bytes,
            '/data free space is below the cached dependency-lock gate',
        )
    else:
        support.require(
            available_bytes >= config.minimum_data_available_bytes,
            '/data free space is below the initial source-build gate',
        )
    for tool in (
        'bash',
        'curl',
        'docker',
        'dockerd',
        'find',
        'git',
        'python3',
        'readlink',
        'sha256sum',
        'stat',
        'tar',
        'timeout',
    ):
        support.require(facts.get(f'tool_{tool}') == 'present', f'{tool} is missing')
    support.require(
        facts.get('accelerator_gate')
        == 'not-required-build-has-zero-device-mappings',
        'zero-device build contract drifted',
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
        evidence.json(
            'source.json',
            {
                'head': expected_head,
                'tools': {
                    path.name: support.sha256_file(path)
                    for path in config.tool_files()
                },
            },
        )

        failed_step = 'plan'
        plan = build_plan.plan_value(config)
        dockerfile = build_plan.dockerfile(config)
        support.require(plan['device_mappings'] == [], 'build plan maps devices')
        support.require('--device' not in dockerfile, 'Dockerfile maps a device')
        support.require('/dev/kfd' not in dockerfile, 'Dockerfile references KFD')
        support.require('/dev/dri' not in dockerfile, 'Dockerfile references DRI')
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
        exit_code = 0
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
        manifest_sha256 = evidence.seal()
        print(
            json.dumps(
                {
                    'evidence': str(evidence.path),
                    'failed_step': failed_step,
                    'manifest_sha256': manifest_sha256,
                    'status': status,
                },
                indent=2,
                sort_keys=True,
            )
        )
    return exit_code


def main() -> None:
    """Parse the frozen source identity and evidence destination."""
    parser = argparse.ArgumentParser()
    parser.add_argument('--expected-head', required=True)
    parser.add_argument('--evidence', required=True, type=Path)
    args = parser.parse_args()
    raise SystemExit(run_preflight(args.expected_head, args.evidence))


if __name__ == '__main__':
    main()
