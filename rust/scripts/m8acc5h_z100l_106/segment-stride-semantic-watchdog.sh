#!/usr/bin/env bash
set -o errexit -o nounset -o pipefail

umask 077

readonly SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
readonly REPO_ROOT="$(cd "$SCRIPT_DIR/../../.." && pwd -P)"
# shellcheck disable=SC1091
source "$REPO_ROOT/hack/lib/init.sh"

set +o errexit
timeout --foreground --signal=TERM --kill-after=300 14400 \
  bash "$SCRIPT_DIR/segment-stride-semantic-executor.sh"
executor_exit=$?
set -o errexit

if [[ "$executor_exit" -ne 0 && \
  -d "${Z100L_SEGSTRIDE_SEMANTIC_FORMAL_EVIDENCE:?formal evidence is required}" && \
  ! -e "${Z100L_SEGSTRIDE_SEMANTIC_WATCHDOG_CLEANUP_EVIDENCE:?watchdog cleanup is required}" ]]; then
  Z100L_SEGSTRIDE_SEMANTIC_CLEANUP_EVIDENCE="$Z100L_SEGSTRIDE_SEMANTIC_WATCHDOG_CLEANUP_EVIDENCE" \
    bash "$SCRIPT_DIR/segment-stride-semantic-cleanup.sh" || true
fi

exit "$executor_exit"
