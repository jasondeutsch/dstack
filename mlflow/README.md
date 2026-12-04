# Local MLflow for Pi

Run Pi with traces in a local MLflow browser UI. This integration uses the standalone [Pi MLflow extension](https://github.com/desek/agent-observability/tree/main/packages/pi-mlflow-tracing) and works independently of Pi Observe.

## Start

Use an installed and configured Pi 1.7.0+, a running local Docker Desktop or Docker Engine 28+ with Compose, and `curl`. The first launch fetches the pinned MLflow image and Pi extension. Pi continues to use the model provider configured for the session.

From the project or worktree you want Pi to use, run the launcher from the dstack checkout.

```sh
/absolute/path/to/dstack/mlflow/pi
```

The launcher starts the server, creates the `dstack-pi` experiment if needed, and opens Pi in your current directory with dstack and the tracer loaded for that invocation. It leaves your Pi package settings alone. To use a different host port, run `DSTACK_MLFLOW_PORT=5501 /absolute/path/to/dstack/mlflow/pi`.

Send one prompt in Pi and let it finish. Open <http://127.0.0.1:5500>, select **dstack-pi**, then open **Traces**. A completed Pi interaction should show the model turns and any tool calls. The extension captures activity from the session where it runs. A child Pi session needs to load the extension itself to emit its own traces.

## Stop and store data

```sh
/absolute/path/to/dstack/mlflow/pi --stop
```

The server stays up when Pi exits so its UI is available for inspection. Stopping it preserves the `dstack-mlflow_data` Docker volume containing the SQLite database and artifacts. Remove individual traces in MLflow when they are no longer needed. To permanently clear the whole store, stop the service and run `docker volume rm dstack-mlflow_data` against the same local Docker engine.

The launcher opts that Pi invocation into storing the full conversation and tool inputs and outputs. The published UI and trace endpoint bind to IPv4 loopback, MLflow usage telemetry is disabled for the server and UI, and the launcher selects a local Unix-socket Docker context. Other software running on the same host can access the local server. Use plain `pi` for sessions that should skip this capture.

## Versions

The Compose file pins the [official MLflow image](https://github.com/mlflow/mlflow/pkgs/container/mlflow/versions) at 3.18.0. The launcher loads [`@desek/pi-mlflow-tracing@0.1.0`](https://pi.dev/packages/%40desek/pi-mlflow-tracing?page=62) for one invocation. The extension sends native OTLP traces to [MLflow’s HTTP ingest endpoint](https://mlflow.org/docs/latest/genai/tracing/opentelemetry/ingest/).
