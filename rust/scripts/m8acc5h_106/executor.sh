#!/usr/bin/env bash
set -o errexit -o nounset -o pipefail

umask 077

readonly SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
readonly REPO_ROOT="$(cd "$SCRIPT_DIR/../../.." && pwd -P)"
# shellcheck disable=SC1091
source "$REPO_ROOT/hack/lib/init.sh"

exec python3 "$SCRIPT_DIR/runtime_tool.py" execute \
  --expected-head "${M8ACC5H_EXPECTED_HEAD:?expected HEAD is required}" \
  --preflight "${M8ACC5H_PREFLIGHT_EVIDENCE:?preflight evidence is required}" \
  --preflight-sha "${M8ACC5H_PREFLIGHT_SHA:?preflight SHA is required}" \
  --evidence "${M8ACC5H_FORMAL_EVIDENCE:?formal evidence is required}" \
  --cleanup-evidence "${M8ACC5H_CLEANUP_EVIDENCE:?cleanup evidence is required}" \
  --authorization "${M8ACC5H_AUTHORIZATION:?authorization is required}"
