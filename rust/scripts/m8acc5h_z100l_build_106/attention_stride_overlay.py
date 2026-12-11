"""Validate the frozen vLLM attention overlay and its address contract."""

import hashlib
from pathlib import Path
from typing import Protocol


class AttentionOverlayConfig(Protocol):
    """Describe only the frozen identities required to read the overlay."""

    attention_overlay_path: Path
    attention_overlay_sha256: str


def read_overlay(config: AttentionOverlayConfig) -> str:
    """Return the reviewed overlay after verifying its immutable identity."""
    path = config.attention_overlay_path
    if path.is_symlink() or not path.is_file():
        raise ValueError(f'attention overlay is not a regular file: {path}')
    payload = path.read_bytes()
    digest = hashlib.sha256(payload).hexdigest()
    if digest != config.attention_overlay_sha256:
        raise ValueError(f'attention overlay hash drifted: {digest}')
    text = payload.decode('utf-8')
    if not text.endswith('\n'):
        raise ValueError('attention overlay must end with a newline')
    return text


def scalar_offset(
    token: int,
    head: int,
    segment: int,
    num_heads: int,
    segment_stride: int,
) -> int:
    """Return one scalar-workspace offset used by writer and reducer."""
    return token * num_heads * segment_stride + head * segment_stride + segment


def output_offset(
    token: int,
    head: int,
    segment: int,
    dimension: int,
    num_heads: int,
    segment_stride: int,
    padded_head_size: int,
) -> int:
    """Return one segmented-output offset used by writer and reducer."""
    return (
        scalar_offset(token, head, segment, num_heads, segment_stride)
        * padded_head_size
        + dimension
    )
