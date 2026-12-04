#!/bin/sh
set -eu

fail() {
    printf 'dstack mlflow: %s\n' "$*" >&2
    exit 1
}

if [ "${1:-}" = --help ] || [ "${1:-}" = -h ]; then
    printf '%s\n' 'Usage: mlflow/pi.sh [Pi arguments]' \
        'Start Pi with tracing to a separately running local MLflow server.' \
        'Set DSTACK_MLFLOW_PORT to override the default host port, 5500.'
    exit 0
fi

port=${DSTACK_MLFLOW_PORT:-5500}
case "$port" in
    0*|*[!0-9]*) fail 'DSTACK_MLFLOW_PORT must be a decimal port from 1 to 65535.' ;;
esac
[ "${#port}" -le 5 ] && [ "$port" -le 65535 ] ||
    fail 'DSTACK_MLFLOW_PORT must be a decimal port from 1 to 65535.'

url="http://127.0.0.1:$port"
local_curl() {
    curl --noproxy '*' --fail --silent --max-time 2 "$@"
}

experiment=dstack-pi
experiment_api="$url/api/2.0/mlflow/experiments"
experiment_exists() {
    local_curl --get --data-urlencode "experiment_name=$experiment" \
        "$experiment_api/get-by-name" >/dev/null
}
if experiment_exists || local_curl -H 'Content-Type: application/json' \
    --data "{\"name\":\"$experiment\"}" "$experiment_api/create" >/dev/null || experiment_exists; then
    printf 'MLflow: %s (experiment %s)\n' "$url" "$experiment" >&2
    printf '%s\n' 'This Pi session records prompts, responses, and tool inputs and outputs in local MLflow.' >&2
else
    printf 'MLflow unavailable at %s. Starting Pi without tracing.\n' "$url" >&2
    exec env PI_MLFLOW_ENABLE=0 pi "$@"
fi
exec env \
    PI_MLFLOW_ENABLE=1 \
    PI_MLFLOW_TRACKING_URI="$url" \
    PI_MLFLOW_ENDPOINT="$url/v1/traces" \
    PI_MLFLOW_EXPERIMENT="$experiment" \
    PI_MLFLOW_HEADERS= \
    NO_PROXY="127.0.0.1,localhost${NO_PROXY:+,$NO_PROXY}" \
    no_proxy="127.0.0.1,localhost${no_proxy:+,$no_proxy}" \
    pi -e npm:@desek/pi-mlflow-tracing@0.1.0 "$@"
