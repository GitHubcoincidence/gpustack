#!/usr/bin/env python3
"""Compare gfx906 unified-attention kernels with the in-tree eager reference."""

import argparse
import hashlib
import json
import math
import os
import subprocess
import sys
import time
from typing import Any, Dict, List


DTYPES = ('bfloat16', 'float16')
DECODE_KV_LENGTHS = (44, 128, 512, 2048)
DECODE_VARIANTS = ('default-segments', 'one-segment')
QUERY_HEADS = 14
KV_HEADS = 2
HEAD_SIZE = 64
BLOCK_SIZE = 16
PREFILL_QUERY_LENGTH = 43
RUNS_PER_CASE = 3
SEED = 20261211
TOLERANCES = {
    'bfloat16': {'atol': 0.03, 'rtol': 0.03},
    'float16': {'atol': 0.001, 'rtol': 0.001},
}


def planned_cases() -> List[Dict[str, Any]]:
    """Return the frozen matrix in deterministic execution order."""
    cases: List[Dict[str, Any]] = []
    for dtype in DTYPES:
        cases.append(
            {
                'id': f'prefill-{dtype}-2d',
                'phase': 'prefill',
                'dtype': dtype,
                'query_length': PREFILL_QUERY_LENGTH,
                'kv_length': PREFILL_QUERY_LENGTH,
                'segments': None,
            }
        )
        for kv_length in DECODE_KV_LENGTHS:
            for variant in DECODE_VARIANTS:
                cases.append(
                    {
                        'id': f'decode-{dtype}-kv{kv_length}-{variant}',
                        'phase': 'decode',
                        'dtype': dtype,
                        'query_length': 1,
                        'kv_length': kv_length,
                        'segments': 'default' if variant == 'default-segments' else 1,
                    }
                )
    return cases


def tolerance_for(dtype: str) -> Dict[str, float]:
    """Return the frozen numerical classification threshold."""
    return dict(TOLERANCES[dtype])


def parse_json_record(stdout: str) -> Dict[str, Any]:
    """Extract the final JSON object while retaining preceding diagnostics."""
    for line in reversed(stdout.splitlines()):
        try:
            value = json.loads(line)
        except json.JSONDecodeError:
            continue
        if isinstance(value, dict) and isinstance(value.get('case_id'), str):
            return value
    raise RuntimeError('case emitted no JSON record')


def tensor_sha256(value: Any) -> str:
    """Hash a tensor through a stable float32 CPU representation."""
    data = value.detach().float().cpu().contiguous().numpy().tobytes()
    return hashlib.sha256(data).hexdigest()


def first_index(flat_index: int, shape: List[int]) -> List[int]:
    """Convert one flat mismatch offset into tensor coordinates."""
    coordinates = []
    remainder = flat_index
    for size in reversed(shape):
        coordinates.append(remainder % size)
        remainder //= size
    return list(reversed(coordinates))


def compare_output(
    actual: Any, reference: Any, tolerance: Dict[str, float]
) -> Dict[str, Any]:
    """Measure finite values, numerical error, and the first tolerance breach."""
    import torch

    actual_f = actual.float()
    reference_f = reference.float()
    finite = torch.isfinite(actual_f)
    nan_count = int(torch.isnan(actual_f).sum().item())
    inf_count = int(torch.isinf(actual_f).sum().item())
    difference = (actual_f - reference_f).abs()
    allowed = tolerance['atol'] + tolerance['rtol'] * reference_f.abs()
    mismatch = (~finite) | (difference > allowed)
    mismatch_flat = mismatch.reshape(-1).nonzero()
    first_mismatch = None
    if mismatch_flat.numel() > 0:
        first_mismatch = first_index(int(mismatch_flat[0].item()), list(actual.shape))

    finite_difference = difference[finite]
    max_abs = (
        float(finite_difference.max().item()) if finite_difference.numel() else None
    )
    relative = difference / reference_f.abs().clamp_min(1e-12)
    finite_relative = relative[finite & torch.isfinite(relative)]
    max_relative = (
        float(finite_relative.max().item()) if finite_relative.numel() else None
    )
    return {
        'first_mismatch': first_mismatch,
        'inf_count': inf_count,
        'max_abs_error': max_abs,
        'max_rel_error': max_relative,
        'mismatch_count': int(mismatch.sum().item()),
        'nan_count': nan_count,
        'within_tolerance': bool(mismatch.sum().item() == 0),
    }


def torch_dtype(name: str) -> Any:
    """Resolve the two frozen dtypes without accepting aliases."""
    import torch

    return {'bfloat16': torch.bfloat16, 'float16': torch.float16}[name]


def inputs_for(case: Dict[str, Any]) -> Dict[str, Any]:
    """Create deterministic Q/K/V tensors shared by both compared paths."""
    import torch

    kv_length = case['kv_length']
    query_length = case['query_length']
    num_blocks = math.ceil(kv_length / BLOCK_SIZE)
    generator = torch.Generator(device='cpu')
    generator.manual_seed(SEED + kv_length + query_length)
    dtype = torch_dtype(case['dtype'])

    def random(shape: Any) -> Any:
        return torch.randn(shape, dtype=torch.float32, generator=generator).to(
            device='cuda', dtype=dtype
        )

    return {
        'q': random((query_length, QUERY_HEADS, HEAD_SIZE)),
        'k': random((num_blocks, BLOCK_SIZE, KV_HEADS, HEAD_SIZE)),
        'v': random((num_blocks, BLOCK_SIZE, KV_HEADS, HEAD_SIZE)),
        'block_table': torch.arange(
            num_blocks, device='cuda', dtype=torch.int32
        ).reshape(1, -1),
        'cu_seqlens_q': torch.tensor(
            [0, query_length], device='cuda', dtype=torch.int32
        ),
        'seqused_k': torch.tensor([kv_length], device='cuda', dtype=torch.int32),
    }


def eager_reference(case: Dict[str, Any], tensors: Dict[str, Any]) -> Any:
    """Run the exact eager functions used by the validated fallback."""
    import torch
    from vllm.attention.ops.triton_unified_attention import (
        _unified_attention_decode_eager,
        _unified_attention_eager,
    )

    output = torch.empty_like(tensors['q'])
    common = {
        'q': tensors['q'],
        'k': tensors['k'],
        'v': tensors['v'],
        'out': output,
        'seqused_k': tensors['seqused_k'],
        'block_table': tensors['block_table'],
        'softmax_scale': HEAD_SIZE**-0.5,
        'causal': True,
        'window_size': (-1, -1),
    }
    if case['phase'] == 'prefill':
        _unified_attention_eager(
            **common,
            cu_seqlens_q=tensors['cu_seqlens_q'],
        )
    else:
        _unified_attention_decode_eager(
            **common,
            max_seqlen_k=case['kv_length'],
        )
    torch.cuda.synchronize()
    return output


def unified_output(case: Dict[str, Any], tensors: Dict[str, Any]) -> Any:
    """Run the v1 unified-attention route selected by the real workload shape."""
    import torch
    from vllm.v1.attention.ops import triton_unified_attention as unified

    output = torch.full_like(tensors['q'], float('nan'))
    segments = case['segments']
    segment_output = segment_max = segment_sum = None
    threshold = None
    if case['phase'] == 'decode':
        if segments == 'default':
            segments = max(unified.gfx906_decode_segments_capacity(), 16)
        threshold = 32
        segment_output = torch.empty(
            1,
            QUERY_HEADS,
            segments,
            HEAD_SIZE,
            device='cuda',
            dtype=torch.float32,
        )
        segment_max = torch.empty(
            1, QUERY_HEADS, segments, device='cuda', dtype=torch.float32
        )
        segment_sum = torch.empty_like(segment_max)

    unified.unified_attention(
        q=tensors['q'],
        k=tensors['k'],
        v=tensors['v'],
        out=output,
        cu_seqlens_q=tensors['cu_seqlens_q'],
        max_seqlen_q=case['query_length'],
        seqused_k=tensors['seqused_k'],
        max_seqlen_k=case['kv_length'],
        softmax_scale=HEAD_SIZE**-0.5,
        causal=True,
        window_size=(-1, -1),
        block_table=tensors['block_table'],
        softcap=0.0,
        q_descale=None,
        k_descale=None,
        v_descale=None,
        seq_threshold_3D=threshold,
        num_par_softmax_segments=segments,
        softmax_segm_output=segment_output,
        softmax_segm_max=segment_max,
        softmax_segm_expsum=segment_sum,
    )
    torch.cuda.synchronize()
    return output


def run_case(case: Dict[str, Any]) -> Dict[str, Any]:
    """Run one isolated shape three times against one eager reference."""
    import torch
    import triton
    import vllm

    tensors = inputs_for(case)
    reference = eager_reference(case, tensors)
    tolerance = tolerance_for(case['dtype'])
    runs = []
    for index in range(RUNS_PER_CASE):
        started = time.perf_counter()
        actual = unified_output(case, tensors)
        elapsed_ms = (time.perf_counter() - started) * 1000
        runs.append(
            {
                'elapsed_ms': elapsed_ms,
                'index': index,
                'output_sha256': tensor_sha256(actual),
                **compare_output(actual, reference, tolerance),
            }
        )
    hashes = [run['output_sha256'] for run in runs]
    return {
        **case,
        'case_id': case['id'],
        'device_name': torch.cuda.get_device_name(0),
        'deterministic': len(set(hashes)) == 1,
        'reference_sha256': tensor_sha256(reference),
        'runs': runs,
        'status': 'comparison',
        'tolerance': tolerance,
        'torch_version': torch.__version__,
        'triton_version': triton.__version__,
        'vllm_version': vllm.__version__,
    }


def orchestrate() -> Dict[str, Any]:
    """Execute every case in a child so one kernel failure retains other evidence."""
    records = []
    for case in planned_cases():
        command = [sys.executable, os.path.abspath(__file__), 'case', case['id']]
        try:
            result = subprocess.run(
                command,
                stdout=subprocess.PIPE,
                stderr=subprocess.PIPE,
                text=True,
                timeout=900,
                check=False,
            )
            if result.returncode == 0:
                record = parse_json_record(result.stdout)
            else:
                record = {
                    **case,
                    'case_id': case['id'],
                    'returncode': result.returncode,
                    'status': 'execution_error',
                    'stderr_tail': result.stderr[-4000:],
                    'stdout_tail': result.stdout[-4000:],
                }
        except subprocess.TimeoutExpired as error:
            record = {
                **case,
                'case_id': case['id'],
                'status': 'timeout',
                'stderr_tail': (error.stderr or '')[-4000:],
                'stdout_tail': (error.stdout or '')[-4000:],
            }
        records.append(record)

    comparisons = [record for record in records if record['status'] == 'comparison']
    mismatches = [
        record
        for record in comparisons
        if not record['deterministic']
        or not all(run['within_tolerance'] for run in record['runs'])
    ]
    errors = [record for record in records if record['status'] != 'comparison']
    return {
        'cases': records,
        'matrix': {
            'block_size': BLOCK_SIZE,
            'decode_kv_lengths': list(DECODE_KV_LENGTHS),
            'dtypes': list(DTYPES),
            'head_size': HEAD_SIZE,
            'kv_heads': KV_HEADS,
            'prefill_query_length': PREFILL_QUERY_LENGTH,
            'query_heads': QUERY_HEADS,
            'runs_per_case': RUNS_PER_CASE,
            'seed': SEED,
            'tolerances': TOLERANCES,
        },
        'summary': {
            'comparison_cases': len(comparisons),
            'error_cases': len(errors),
            'mismatch_cases': len(mismatches),
            'planned_cases': len(records),
        },
    }


def main() -> None:
    """Dispatch orchestration or one isolated kernel case."""
    parser = argparse.ArgumentParser()
    subcommands = parser.add_subparsers(dest='command', required=True)
    case_parser = subcommands.add_parser('case')
    case_parser.add_argument('case_id')
    subcommands.add_parser('orchestrate')
    args = parser.parse_args()
    if args.command == 'orchestrate':
        print(json.dumps(orchestrate(), sort_keys=True))
        return
    cases = {case['id']: case for case in planned_cases()}
    if args.case_id not in cases:
        raise SystemExit(f'unknown case: {args.case_id}')
    print(json.dumps(run_case(cases[args.case_id]), sort_keys=True))


if __name__ == '__main__':
    main()
