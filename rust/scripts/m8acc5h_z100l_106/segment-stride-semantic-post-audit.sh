#!/usr/bin/env bash
set -o errexit -o nounset -o pipefail

umask 077

readonly SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
readonly REPO_ROOT="$(cd "$SCRIPT_DIR/../../.." && pwd -P)"
# shellcheck disable=SC1091
source "$REPO_ROOT/hack/lib/init.sh"

exec python3 "$SCRIPT_DIR/segment_stride_semantic_tool.py" post-audit \
  --preflight "${Z100L_SEGSTRIDE_SEMANTIC_PREFLIGHT_EVIDENCE:?preflight evidence is required}" \
  --preflight-sha "${Z100L_SEGSTRIDE_SEMANTIC_PREFLIGHT_SHA:?preflight SHA is required}" \
  --evidence "${Z100L_SEGSTRIDE_SEMANTIC_AUDIT_EVIDENCE:?post-audit evidence is required}"
