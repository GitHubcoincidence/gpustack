#!/usr/bin/env python3
"""Verify that Torch and the patched Triton execute on exactly one Z100L."""

import json

import torch
import triton
import triton.language as tl


@triton.jit
def add_kernel(left, right, output, size: tl.constexpr):
    """Add a small vector to force compilation and execution on the DCU."""
    offsets = tl.arange(0, size)
    values = tl.load(left + offsets) + tl.load(right + offsets)
    tl.store(output + offsets, values)


def main() -> None:
    """Run deterministic Torch and Triton computations and emit JSON evidence."""
    device_count = torch.cuda.device_count()
    if device_count != 1:
        raise RuntimeError(f'expected exactly one visible DCU, got {device_count}')
    device_name = torch.cuda.get_device_name(0)
    if 'Z100L' not in device_name:
        raise RuntimeError(f'unexpected accelerator: {device_name}')

    torch.manual_seed(368)
    left = torch.arange(256, device='cuda', dtype=torch.float32)
    right = torch.full((256,), 2.0, device='cuda', dtype=torch.float32)
    output = torch.empty_like(left)
    add_kernel[(1,)](left, right, output, size=256)
    torch.cuda.synchronize()
    expected = left + right
    if not torch.equal(output, expected):
        raise RuntimeError('Triton vector result differs from the Torch reference')

    print(
        json.dumps(
            {
                'device_count': device_count,
                'device_name': device_name,
                'torch_hip': torch.version.hip,
                'torch_version': torch.__version__,
                'triton_version': triton.__version__,
                'vector_sum': float(output.sum().cpu()),
            },
            sort_keys=True,
        )
    )


if __name__ == '__main__':
    main()
