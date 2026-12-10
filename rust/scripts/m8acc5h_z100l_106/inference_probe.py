#!/usr/bin/env python3
"""Verify deterministic and semantically exact chat responses."""

import argparse
import json
import urllib.request
from typing import Any, Optional, Tuple


EXPECTED_CHAT_CONTENT = 'HYGON_OK'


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
    """Require model discovery and three semantically exact chat responses."""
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
        'messages': [
            {
                'role': 'user',
                'content': f'Reply with exactly: {EXPECTED_CHAT_CONTENT}',
            }
        ],
        'max_tokens': 16,
        'temperature': 0,
        'seed': 368,
    }
    responses = []
    for _ in range(3):
        status, value = request_json(base_url + '/v1/chat/completions', payload)
        if status != 200:
            raise RuntimeError(f'chat completion returned HTTP {status}')
        choices = value.get('choices')
        if not isinstance(choices, list) or len(choices) != 1:
            raise RuntimeError('chat completion must contain one choice')
        message = choices[0].get('message')
        if not isinstance(message, dict):
            raise RuntimeError('chat completion message is missing')
        content = message.get('content')
        if not isinstance(content, str):
            raise RuntimeError('chat completion content is missing')
        normalized = content.strip()
        if normalized != EXPECTED_CHAT_CONTENT:
            raise RuntimeError(
                f'chat completion content mismatch: {normalized!r}'
            )
        responses.append(normalized)
    if len(set(responses)) != 1:
        raise RuntimeError('temperature-zero chat responses are not deterministic')

    print(
        json.dumps(
            {
                'chat_count': len(responses),
                'chat_content': responses[0],
                'model': args.model,
                'model_ids': model_ids,
            },
            ensure_ascii=False,
            sort_keys=True,
        )
    )


if __name__ == '__main__':
    main()
