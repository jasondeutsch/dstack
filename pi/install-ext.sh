#!/usr/bin/env bash
set -euo pipefail

usage() {
    printf 'Usage: %s [-l|--local] [--approve]\n' "${0##*/}"
    printf 'Install the dstack Pi extensions for the user, or for the current project with -l.\n'
    printf 'Use --approve to grant Pi trust to a project you have reviewed.\n'
}

install_args=(install)
while (( $# )); do
    case "$1" in
        -l|--local) install_args+=(-l) ;;
        --approve) install_args+=(--approve) ;;
        -h|--help) usage; exit 0 ;;
        *) usage >&2; exit 2 ;;
    esac
    shift
done

for tool in pi npm; do
    if ! command -v "$tool" >/dev/null 2>&1; then
        printf '%s is required.\n' "$tool" >&2
        exit 1
    fi
done

dstack_dir="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd -P)"
mlflow_extension="$dstack_dir/observability/mlflow/pi-tracing-extension"
npm ci --prefix "$mlflow_extension"

packages=(
    "$dstack_dir"
    'npm:pi-subagents@0.90.0'
    "$dstack_dir/observability/pi-observe/pi-observe-extension"
    "$mlflow_extension"
    'npm:@agnishc/edb-context-viewer@0.21.6'
)
for package in "${packages[@]}"; do
    pi "${install_args[@]}" "$package"
done

printf 'Start a fresh Pi session and use /context to open the context viewer.\n'
