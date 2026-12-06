#!/usr/bin/env bash
set -o errexit -o nounset -o pipefail

umask 077

readonly SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
readonly REPO_ROOT="$(cd "$SCRIPT_DIR/../../.." && pwd -P)"
# shellcheck disable=SC1091
source "$REPO_ROOT/hack/lib/init.sh"

if [[ $# -ne 1 ]]; then
  printf 'usage: %s EVIDENCE_DIRECTORY\n' "$0" >&2
  exit 2
fi

exec python3 "$SCRIPT_DIR/dependency_lock.py" \
  --cleanup-only \
  --evidence "$1"
