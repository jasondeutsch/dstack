# Local MLflow for Pi

Start MLflow on its own from the dstack checkout:

```sh
docker compose -p dstack-mlflow -f mlflow/compose.yaml up -d
```

Open [http://127.0.0.1:5500](http://127.0.0.1:5500). The server can run on its own between Pi sessions.

For a Pi session with tracing, run `/path/to/dstack/mlflow/pi.sh` from the project you want Pi to work in. From the dstack checkout, use `./mlflow/pi.sh`. After Pi finishes a prompt, open **dstack-pi → Traces** in MLflow. The [tracing extension](https://github.com/desek/agent-observability/tree/main/packages/pi-mlflow-tracing) saves prompts, responses, and tool inputs and outputs locally. If MLflow is unavailable, the launcher starts Pi with tracing disabled.

If port 5500 is in use, set `DSTACK_MLFLOW_PORT=5501` for both the Compose start command and the Pi tracing command.

## Stop MLflow

```sh
docker compose -p dstack-mlflow -f mlflow/compose.yaml down
```

Stopping MLflow preserves traces in the `dstack-mlflow_data` volume.
