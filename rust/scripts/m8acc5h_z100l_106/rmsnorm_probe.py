#!/usr/bin/env python3
"""Exercise the vLLM RMSNorm path and compare it with a Torch reference."""

import json

import torch
from vllm.config import VllmConfig, set_current_vllm_config
from vllm.model_executor.layers.layernorm import RMSNorm


def reference_rmsnorm(
    value: torch.Tensor, weight: torch.Tensor, eps: float
) -> torch.Tensor:
    """Compute RMSNorm in FP32 before restoring the input dtype."""
    variance = value.float().pow(2).mean(dim=-1, keepdim=True)
    normalized = value.float() * torch.rsqrt(variance + eps)
    return (normalized * weight.float()).to(value.dtype)


def main() -> None:
    """Run the same public layer path used by vLLM model execution."""
    if torch.cuda.device_count() != 1:
        raise RuntimeError('RMSNorm probe requires exactly one visible DCU')

    torch.manual_seed(368)
    eps = 1e-6
    value = torch.randn(4, 128, device='cuda', dtype=torch.bfloat16)
    # Direct CustomOp tests need the configuration context used by model loading.
    with set_current_vllm_config(VllmConfig()):
        layer = RMSNorm(128, eps=eps).to(device='cuda', dtype=torch.bfloat16)
        with torch.no_grad():
            layer.weight.copy_(
                torch.linspace(0.75, 1.25, 128, device='cuda', dtype=torch.bfloat16)
            )
            output = layer(value)
    torch.cuda.synchronize()

    if isinstance(output, tuple):
        output = output[0]
    expected = reference_rmsnorm(value, layer.weight, eps)
    difference = (output.float() - expected.float()).abs()
    max_abs_error = float(difference.max().cpu())
    max_rel_error = float(
        (difference / expected.float().abs().clamp_min(1e-5)).max().cpu()
    )
    if not torch.allclose(output.float(), expected.float(), atol=0.03, rtol=0.03):
        raise RuntimeError(
            f'RMSNorm differs from reference: abs={max_abs_error}, '
            f'rel={max_rel_error}'
        )

    print(
        json.dumps(
            {
                'device_count': torch.cuda.device_count(),
                'dtype': str(output.dtype),
                'max_abs_error': max_abs_error,
                'max_rel_error': max_rel_error,
                'shape': list(output.shape),
            },
            sort_keys=True,
        )
    )


if __name__ == '__main__':
    main()
