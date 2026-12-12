#!/usr/bin/env bash
set -euo pipefail

dstack_dir="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd -P)"
scope=user

if [[ $# -eq 2 && "$1" == "--scope" ]]; then
  scope="$2"
elif [[ $# -ne 0 ]]; then
  echo "Usage: $0 [--scope user|local]" >&2
  exit 2
fi
case "$scope" in
  user|local) ;;
  *) echo "Choose user or local scope for a checkout-based install." >&2; exit 2 ;;
esac

command -v claude >/dev/null || { echo "Install Claude Code and put claude on PATH." >&2; exit 1; }
command -v node >/dev/null || { echo "Install Node.js 22.19+ and put node on PATH." >&2; exit 1; }
node -e 'const [major, minor] = process.versions.node.split(".").map(Number); if (major < 22 || (major === 22 && minor < 19)) { console.error("Node.js 22.19+ is required."); process.exit(1); }'
claude plugin validate "$dstack_dir/.claude-plugin/marketplace.json"
claude plugin marketplace add "$dstack_dir" --scope "$scope"
claude plugin install dstack@dstack --scope "$scope"
echo "Start a new Claude session to load dstack. For MLflow, launch with: node \"$dstack_dir/claude/launch.ts\""
