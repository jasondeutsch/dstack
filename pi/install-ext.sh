#!/usr/bin/env bash
set -euo pipefail

dstack_dir="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd -P)"
mlflow_extension="$dstack_dir/observability/mlflow/pi-tracing-extension"

npm ci --prefix "$mlflow_extension"
pi install "$@" "$dstack_dir"
pi install "$@" npm:pi-subagents
pi install "$@" "$dstack_dir/observability/pi-observe/pi-observe-extension"
pi install "$@" "$mlflow_extension"
pi install "$@" npm:@agnishc/edb-context-viewer
