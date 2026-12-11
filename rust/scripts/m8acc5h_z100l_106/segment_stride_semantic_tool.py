#!/usr/bin/env python3
"""Run the repaired Runner through the frozen vLLM natural prompts."""

import json

import eager_fallback_tool
import preflight
import runtime_tool
from segment_stride_semantic_config import SegmentStrideSemanticConfig


def main() -> None:
    """Dispatch the selected Segment-stride semantic stage."""
    args = eager_fallback_tool.build_parser().parse_args()
    config = SegmentStrideSemanticConfig()
    if args.command == 'plan':
        print(
            json.dumps(
                eager_fallback_tool.plan_value(config),
                indent=2,
                sort_keys=True,
            )
        )
        raise SystemExit(0)
    if args.command == 'preflight':
        raise SystemExit(
            preflight.run_preflight(args.expected_head, args.evidence, config)
        )
    if args.command == 'execute':
        raise SystemExit(
            eager_fallback_tool.execute_with_config(
                args,
                config,
                'segment-stride-semantic-result.json',
                'segment_stride_semantic',
                'segment_stride_semantic_vllm',
            )
        )
    if args.command == 'cleanup':
        raise SystemExit(runtime_tool.cleanup_command(args, config))
    raise SystemExit(runtime_tool.post_audit(args, config))


if __name__ == '__main__':
    main()
