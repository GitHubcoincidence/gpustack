#!/usr/bin/env python3
"""Run the same natural prompts through Transformers or an OpenAI endpoint."""

import argparse
import json
import urllib.request
from typing import Any, Dict, List, Optional, Tuple


CASES = (
    {
        'id': 'arithmetic',
        'prompt': 'What is 2 + 2? Reply with only the number.',
        'expected': '4',
    },
    {
        'id': 'capital',
        'prompt': ('What is the capital of France? Reply with only the city name.'),
        'expected': 'Paris',
    },
)


def validate_cases(results: List[Dict[str, Any]]) -> None:
    """Require one exact, short answer for every frozen natural prompt."""
    expected = {case['id']: case['expected'] for case in CASES}
    actual = {result.get('id'): result for result in results}
    if set(actual) != set(expected):
        raise RuntimeError(f'natural prompt cases drifted: {sorted(actual)}')
    for case_id, expected_content in expected.items():
        content = actual[case_id].get('content')
        if content != expected_content:
            raise RuntimeError(f'natural prompt mismatch for {case_id}: {content!r}')


def request_json(url: str, body: Optional[Any] = None) -> Tuple[int, Any]:
    """Issue one bounded loopback JSON request."""
    data = None if body is None else json.dumps(body).encode('utf-8')
    headers = {'Accept': 'application/json'}
    if data is not None:
        headers['Content-Type'] = 'application/json'
    request = urllib.request.Request(
        url,
        data=data,
        method='GET' if data is None else 'POST',
        headers=headers,
    )
    with urllib.request.urlopen(request, timeout=30) as response:
        return response.status, json.loads(response.read())


def run_transformers(model_path: str, device: str) -> Dict[str, Any]:
    """Generate the frozen prompts with one direct Transformers model."""
    import torch
    from transformers import AutoModelForCausalLM, AutoTokenizer

    if device == 'cpu':
        if torch.cuda.is_available() or torch.cuda.device_count() != 0:
            raise RuntimeError('CPU baseline unexpectedly discovered an accelerator')
        dtype = torch.float32
    else:
        if not torch.cuda.is_available() or torch.cuda.device_count() != 1:
            raise RuntimeError('direct DCU probe requires exactly one accelerator')
        dtype = torch.bfloat16

    tokenizer = AutoTokenizer.from_pretrained(
        model_path,
        local_files_only=True,
    )
    model = AutoModelForCausalLM.from_pretrained(
        model_path,
        dtype=dtype,
        local_files_only=True,
        low_cpu_mem_usage=True,
    )
    if device == 'cuda':
        model = model.to('cuda')
    model.eval()

    results = []
    for case in CASES:
        rendered = tokenizer.apply_chat_template(
            [{'role': 'user', 'content': case['prompt']}],
            tokenize=False,
            add_generation_prompt=True,
        )
        inputs = tokenizer(rendered, return_tensors='pt')
        if device == 'cuda':
            inputs = {key: value.to('cuda') for key, value in inputs.items()}
        with torch.inference_mode():
            generated = model.generate(
                **inputs,
                do_sample=False,
                max_new_tokens=16,
                pad_token_id=tokenizer.eos_token_id,
            )
        generated_ids = generated[0, inputs['input_ids'].shape[1] :]
        raw_content = tokenizer.decode(
            generated_ids.detach().cpu(), skip_special_tokens=True
        )
        results.append(
            {
                'content': raw_content.strip(),
                'expected': case['expected'],
                'generated_token_ids': generated_ids.detach().cpu().tolist(),
                'id': case['id'],
                'input_token_count': int(inputs['input_ids'].shape[1]),
                'prompt': case['prompt'],
            }
        )

    value = {
        'backend': f'transformers-{device}',
        'cases': results,
        'device_count': torch.cuda.device_count(),
        'dtype': str(next(model.parameters()).dtype),
    }
    print(json.dumps(value, ensure_ascii=False, sort_keys=True), flush=True)
    validate_cases(results)
    return value


def run_http(base_url: str, model: str) -> Dict[str, Any]:
    """Generate the frozen prompts through one local vLLM endpoint."""
    root = base_url.rstrip('/')
    status, models = request_json(root + '/v1/models')
    if status != 200:
        raise RuntimeError(f'model discovery returned HTTP {status}')
    model_ids = [item.get('id') for item in models.get('data', [])]
    if model not in model_ids:
        raise RuntimeError(f'expected model is absent: {model_ids}')

    results = []
    for case in CASES:
        payload = {
            'model': model,
            'messages': [{'role': 'user', 'content': case['prompt']}],
            'max_tokens': 16,
            'temperature': 0,
            'seed': 368,
        }
        response_status, value = request_json(root + '/v1/chat/completions', payload)
        if response_status != 200:
            raise RuntimeError(
                f'{case["id"]} completion returned HTTP {response_status}'
            )
        choices = value.get('choices')
        if not isinstance(choices, list) or len(choices) != 1:
            raise RuntimeError(f'{case["id"]} returned invalid choices')
        message = choices[0].get('message')
        content = message.get('content') if isinstance(message, dict) else None
        if not isinstance(content, str):
            raise RuntimeError(f'{case["id"]} content is missing')
        results.append(
            {
                'content': content.strip(),
                'expected': case['expected'],
                'id': case['id'],
                'prompt': case['prompt'],
            }
        )

    output = {
        'backend': 'vllm-http',
        'cases': results,
        'model': model,
        'model_ids': model_ids,
    }
    print(json.dumps(output, ensure_ascii=False, sort_keys=True), flush=True)
    validate_cases(results)
    return output


def main() -> None:
    """Dispatch the direct Transformers or local HTTP probe."""
    parser = argparse.ArgumentParser()
    subcommands = parser.add_subparsers(dest='command', required=True)
    transformers_parser = subcommands.add_parser('transformers')
    transformers_parser.add_argument('--model-path', required=True)
    transformers_parser.add_argument('--device', choices=('cpu', 'cuda'), required=True)
    http_parser = subcommands.add_parser('http')
    http_parser.add_argument('--base-url', required=True)
    http_parser.add_argument('--model', required=True)
    args = parser.parse_args()
    if args.command == 'transformers':
        run_transformers(args.model_path, args.device)
        return
    run_http(args.base_url, args.model)


if __name__ == '__main__':
    main()
