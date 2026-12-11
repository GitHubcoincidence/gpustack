#!/usr/bin/env python3
"""Govern the 18-case differential for the segment-stride Runner image."""

from attention_kernel_overlay_config import AttentionKernelOverlayConfig
from attention_kernel_tool import build_parser, dispatch


def main() -> None:
    """Dispatch the overlay candidate command surface."""
    args = build_parser().parse_args()
    raise SystemExit(dispatch(args, AttentionKernelOverlayConfig()))


if __name__ == '__main__':
    main()
