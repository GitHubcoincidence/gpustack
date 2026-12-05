#!/usr/bin/env python3
"""Verify deterministic OpenAI-compatible completion responses."""

import argparse
import json
import urllib.request
from typing import Any, Optional, Tuple


def request_json(
    url: str, body: Optional[Any] = None
) -> Tuple[int, Any]:
    """Issue one bounded loopback JSON request without credentials."""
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


def main() -> None:
    """Require model discovery and three identical non-empty completions."""
    parser = argparse.ArgumentParser()
    parser.add_argument('--base-url', required=True)
    parser.add_argument('--model', required=True)
    args = parser.parse_args()

    base_url = args.base_url.rstrip('/')
    model_status, models = request_json(base_url + '/v1/models')
    if model_status != 200:
        raise RuntimeError(f'model discovery returned HTTP {model_status}')
    model_ids = [item.get('id') for item in models.get('data', [])]
    if args.model not in model_ids:
        raise RuntimeError(f'expected model is absent: {model_ids}')

    payload = {
        'model': args.model,
        'prompt': 'The next token after A is',
        'max_tokens': 8,
        'temperature': 0,
        'seed': 368,
    }
    responses = []
    for _ in range(3):
        status, value = request_json(base_url + '/v1/completions', payload)
        if status != 200:
            raise RuntimeError(f'completion returned HTTP {status}')
        text = value.get('choices', [{}])[0].get('text')
        if not isinstance(text, str) or not text:
            raise RuntimeError('completion text is empty')
        responses.append(text)
    if len(set(responses)) != 1:
        raise RuntimeError('temperature-zero completions are not deterministic')

    print(
        json.dumps(
            {
                'completion_count': len(responses),
                'completion_text': responses[0],
                'model': args.model,
                'model_ids': model_ids,
            },
            ensure_ascii=False,
            sort_keys=True,
        )
    )


if __name__ == '__main__':
    main()
