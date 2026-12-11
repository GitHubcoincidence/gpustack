#!/usr/bin/env bash
set -o errexit -o nounset -o pipefail

umask 077

readonly SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
readonly REPO_ROOT="$(cd "$SCRIPT_DIR/../../.." && pwd -P)"
# shellcheck disable=SC1091
source "$REPO_ROOT/hack/lib/init.sh"

exec python3 "$SCRIPT_DIR/attention_kernel_overlay_tool.py" execute \
  --expected-head "${Z100L_ATTN_OVERLAY_EXPECTED_HEAD:?expected HEAD is required}" \
  --preflight "${Z100L_ATTN_OVERLAY_PREFLIGHT_EVIDENCE:?preflight evidence is required}" \
  --preflight-sha "${Z100L_ATTN_OVERLAY_PREFLIGHT_SHA:?preflight SHA is required}" \
  --authorization "${Z100L_ATTN_OVERLAY_AUTHORIZATION:?authorization is required}" \
  --evidence "${Z100L_ATTN_OVERLAY_FORMAL_EVIDENCE:?formal evidence is required}"
