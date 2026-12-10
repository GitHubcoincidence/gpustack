"""Fail-closed helpers for the Z100L source-build harness."""

import hashlib
import json
import os
import re
import stat
import subprocess
from pathlib import Path
from typing import Any, Dict, List, Optional

from config import Config


class GateError(RuntimeError):
    """Raised when a frozen source-build invariant does not match."""


def require(condition: bool, message: str) -> None:
    """Reject the current operation when one invariant is false."""
    if not condition:
        raise GateError(message)


def sha256_file(path: Path) -> str:
    """Hash one regular file without following a replacement symlink."""
    require(path.is_file() and not path.is_symlink(), f'not a regular file: {path}')
    digest = hashlib.sha256()
    with path.open('rb') as stream:
        for block in iter(lambda: stream.read(1024 * 1024), b''):
            digest.update(block)
    return digest.hexdigest()


def private_file(path: Path) -> None:
    """Require a caller-owned 0600 single-link credential file."""
    info = path.lstat()
    require(stat.S_ISREG(info.st_mode), f'credential is not regular: {path}')
    require(not path.is_symlink(), f'credential is a symlink: {path}')
    require(stat.S_IMODE(info.st_mode) == 0o600, f'credential mode is not 0600: {path}')
    require(info.st_nlink == 1, f'credential link count is not one: {path}')
    require(info.st_uid == os.getuid(), f'credential owner is not the caller: {path}')


def run(
    arguments: List[str],
    cwd: Optional[Path] = None,
    timeout: int = 60,
    input_text: Optional[str] = None,
) -> subprocess.CompletedProcess[str]:
    """Run one argv-only command and retain its complete text output."""
    return subprocess.run(
        arguments,
        cwd=cwd,
        input=input_text,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
        timeout=timeout,
        check=False,
    )


def remote(
    config: Config, script: str, timeout: int = 60
) -> subprocess.CompletedProcess[str]:
    """Execute a fixed Bash program through the protected SSH key."""
    return run(config.ssh_command(), timeout=timeout, input_text=script)


def parse_key_values(value: str) -> Dict[str, str]:
    """Parse constrained key=value probe output."""
    parsed: Dict[str, str] = {}
    for line in value.splitlines():
        if '=' not in line:
            continue
        key, item = line.split('=', 1)
        require(key and key not in parsed, f'duplicate fact: {key}')
        parsed[key] = item
    return parsed


def canonicalize_docker_snapshot(value: str) -> str:
    """Normalize unordered Docker CLI fields before comparing daemon inventory."""
    sections: Dict[str, Dict[str, Dict[str, Any]]] = {
        'containers': {},
        'images': {},
    }
    current: Optional[str] = None
    seen_sections = set()
    for line in value.splitlines():
        if line == '[containers]':
            require(
                'containers' not in seen_sections,
                'Docker snapshot section repeats',
            )
            current = 'containers'
            seen_sections.add(current)
            continue
        if line == '[images]':
            require('images' not in seen_sections, 'Docker snapshot section repeats')
            current = 'images'
            seen_sections.add(current)
            continue
        require(current is not None and line, 'Docker snapshot structure is invalid')
        item = json.loads(line)
        require(isinstance(item, dict), 'Docker snapshot entry is not an object')
        identity = item.get('ID')
        require(
            isinstance(identity, str) and identity,
            'Docker snapshot entry identity is missing',
        )
        require(
            identity not in sections[current],
            'Docker snapshot identity is repeated',
        )
        for field in ('Labels', 'Mounts', 'Networks', 'Ports'):
            field_value = item.get(field)
            if isinstance(field_value, str):
                item[field] = ','.join(
                    sorted(
                        part.strip()
                        for part in field_value.split(',')
                        if part.strip()
                    )
                )
        item.pop('RunningFor', None)
        item.pop('CreatedSince', None)
        status = item.get('Status')
        if isinstance(status, str):
            exited = re.match(r'^(Exited \(\d+\))', status)
            restarting = re.match(r'^(Restarting \(\d+\))', status)
            health = re.search(
                r'\((healthy|unhealthy|health: starting)\)$', status
            )
            if exited:
                item['Status'] = exited.group(1)
            elif restarting:
                item['Status'] = restarting.group(1)
            elif status.startswith('Up '):
                item['Status'] = f'Up ({health.group(1)})' if health else 'Up'
        sections[current][identity] = item

    require(
        seen_sections == set(sections),
        'Docker snapshot does not contain both sections',
    )

    lines: List[str] = []
    for section in ('containers', 'images'):
        lines.append(f'[{section}]')
        for identity in sorted(sections[section]):
            lines.append(
                json.dumps(
                    sections[section][identity],
                    ensure_ascii=False,
                    separators=(',', ':'),
                    sort_keys=True,
                )
            )
    return '\n'.join(lines) + '\n'


def validate_authorization(
    path: Path, expected_head: str, preflight_sha256: str, stage: str
) -> Dict[str, Any]:
    """Bind one approval to the exact source and preflight evidence."""
    private_file(path)
    value = json.loads(path.read_text(encoding='utf-8'))
    require(value.get('stage') == stage, 'authorization stage does not match')
    require(value.get('approved') is True, 'authorization is not approved')
    require(value.get('expected_head') == expected_head, 'authorization HEAD drifted')
    require(
        value.get('preflight_manifest_sha256') == preflight_sha256,
        'authorization preflight identity drifted',
    )
    nonce = value.get('nonce')
    require(isinstance(nonce, str) and nonce.strip(), 'authorization nonce is missing')
    return value


def verify_manifest(root: Path, expected_sha256: str) -> None:
    """Verify sealed evidence before allowing a mutating stage."""
    manifest = root / 'manifest.sha256'
    require(
        root.is_dir() and not root.is_symlink(), 'evidence directory is unavailable'
    )
    require(sha256_file(manifest) == expected_sha256, 'evidence identity drifted')
    for line in manifest.read_text(encoding='utf-8').splitlines():
        digest, name = line.split('  ', 1)
        require('/' not in name and name != manifest.name, 'manifest entry is invalid')
        target = root / name
        require(
            target.is_file() and not target.is_symlink(),
            f'evidence file is unavailable: {name}',
        )
        require(sha256_file(target) == digest, f'evidence file drifted: {name}')


class Evidence:
    """Create and seal one protected evidence directory."""

    def __init__(self, path: Path) -> None:
        require(
            not path.exists() and not path.is_symlink(), 'evidence path is occupied'
        )
        path.mkdir(mode=0o700, parents=True)
        self.path = path

    def text(self, name: str, value: str) -> None:
        """Write one protected UTF-8 evidence file."""
        target = self.path / name
        target.write_text(value, encoding='utf-8')
        target.chmod(0o600)

    def json(self, name: str, value: Any) -> None:
        """Write one deterministic protected JSON evidence file."""
        self.text(
            name, json.dumps(value, ensure_ascii=False, indent=2, sort_keys=True) + '\n'
        )

    def seal(self) -> str:
        """Scan and hash every evidence file."""
        secret_patterns = (
            re.compile(rb'gpustack_[A-Za-z0-9_]{20,}'),
            re.compile(rb'Authorization:\s*Bearer', re.IGNORECASE),
            re.compile(rb'BEGIN [A-Z ]*PRIVATE KEY'),
        )
        lines = []
        for path in sorted(self.path.iterdir(), key=lambda item: item.name):
            if path.name == 'manifest.sha256':
                continue
            require(
                path.is_file() and not path.is_symlink(),
                'evidence contains non-file data',
            )
            data = path.read_bytes()
            require(
                not any(pattern.search(data) for pattern in secret_patterns),
                f'evidence secret scan failed: {path.name}',
            )
            lines.append(f'{sha256_file(path)}  {path.name}')
        self.text('manifest.sha256', '\n'.join(lines) + '\n')
        return sha256_file(self.path / 'manifest.sha256')
