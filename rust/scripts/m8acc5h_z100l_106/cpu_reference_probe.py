#!/usr/bin/env python3
"""Run one deterministic Qwen chat entirely on the CPU."""

import argparse
import json


EXPECTED_CHAT_CONTENT = 'HYGON_OK'


def validate_content(content: str) -> str:
    """Return the normalized marker or reject unrelated model output."""
    normalized = content.strip()
    if normalized != EXPECTED_CHAT_CONTENT:
        raise RuntimeError(f'CPU reference content mismatch: {normalized!r}')
    return normalized


def main() -> None:
    """Load the frozen local model in FP32 and generate one CPU response."""
    parser = argparse.ArgumentParser()
    parser.add_argument('--model-path', required=True)
    args = parser.parse_args()

    import torch
    from transformers import AutoModelForCausalLM, AutoTokenizer

    if torch.cuda.is_available() or torch.cuda.device_count() != 0:
        raise RuntimeError('CPU reference unexpectedly discovered an accelerator')

    tokenizer = AutoTokenizer.from_pretrained(
        args.model_path,
        local_files_only=True,
    )
    model = AutoModelForCausalLM.from_pretrained(
        args.model_path,
        dtype=torch.float32,
        local_files_only=True,
        low_cpu_mem_usage=True,
    )
    model.eval()
    rendered = tokenizer.apply_chat_template(
        [
            {
                'role': 'user',
                'content': f'Reply with exactly: {EXPECTED_CHAT_CONTENT}',
            }
        ],
        tokenize=False,
        add_generation_prompt=True,
    )
    inputs = tokenizer(rendered, return_tensors='pt')
    with torch.inference_mode():
        generated = model.generate(
            **inputs,
            do_sample=False,
            max_new_tokens=16,
            pad_token_id=tokenizer.eos_token_id,
        )
    generated_ids = generated[0, inputs['input_ids'].shape[1] :]
    content = tokenizer.decode(generated_ids, skip_special_tokens=True)
    normalized = validate_content(content)
    print(
        json.dumps(
            {
                'accelerator_count': torch.cuda.device_count(),
                'chat_content': normalized,
                'dtype': str(next(model.parameters()).dtype),
                'generated_token_ids': generated_ids.tolist(),
                'input_token_count': inputs['input_ids'].shape[1],
            },
            ensure_ascii=False,
            sort_keys=True,
        )
    )


if __name__ == '__main__':
    main()
