# Local MLflow for Pi

Start MLflow:

```sh
docker compose -p dstack-mlflow -f observability/mlflow/compose.yaml up -d
```

Install the tracing extension once from the same checkout:

```sh
npm ci --prefix observability/mlflow/pi-tracing-extension
pi install "$PWD/observability/mlflow/pi-tracing-extension"
```

If you previously installed `npm:@desek/pi-mlflow-tracing@0.1.0`, remove that Pi package from the scope where you installed it to avoid duplicate conversation traces. The dstack extension uses the same trace builder and exporter.

Enable tracing in the terminal where you run Pi:

```sh
export PI_MLFLOW_ENABLE=1
pi
```

After a reply, open [local MLflow](http://127.0.0.1:5500), select **Default**, then open **Traces**. Pi’s `/new` starts a new trace session. Clear any existing session filter to see it. Run `unset PI_MLFLOW_ENABLE` before starting Pi to disable tracing. Conversation traces include prompts, responses, and tool inputs and outputs.

If you set `DSTACK_MLFLOW_PORT` when starting Compose, set `PI_MLFLOW_TRACKING_URI` to the matching local URL before starting Pi. The ingest endpoint defaults to `/v1/traces` on that URL. You can select a different existing experiment with `PI_MLFLOW_EXPERIMENT`.

## Trace subagents

With [pi-subagents](../../docs/setup.md#subagent-setup), add the tracing extension's absolute file path to `subagents.defaultSubagentOnlyExtensions` in your Pi user settings or project `.pi/settings.json`. Keep the other entries in your list.

```json
{
  "subagents": {
    "defaultSubagentOnlyExtensions": [
      "/absolute/path/to/dstack/observability/mlflow/pi-tracing-extension/index.ts"
    ]
  }
}
```

This loads tracing in local foreground and background children. If an agent defines its own `subagentOnlyExtensions`, add the path to that list too. This setting preserves the agent's other extensions, tools, and skills.

Each parent and child conversation is grouped by its own Pi session ID. **Pi delegation** traces are grouped under the child's session and carry these MLflow tags:

| Tag | Value |
| --- | --- |
| `pi.parent_session_id` | Pi session that launched the child |
| `pi.child_session_id` | Pi session that ran the child |
| `pi.run_id` | Delegation ID assigned by pi-subagents |
| `pi.agent_role` | Child agent profile name |
| `pi.execution_mode` | `foreground` or `background` |
| `pi.task_id` | Structured task ID, when supplied by the delegation event |

To see a session's delegations, filter **Traces** with ``tag.`pi.parent_session_id` = 'SESSION_ID'``. Open a **Pi delegation** trace and use its child session ID to find the child's conversation. A delegation record requires a saved child session. The parent observes background runs for up to one hour while Pi is open. A detached child can still send its own conversation traces after the parent exits, although Pi may exit before recording the relationship.

## Stop MLflow

```sh
docker compose -p dstack-mlflow -f observability/mlflow/compose.yaml down
```

Stopping MLflow preserves traces in the `dstack-mlflow_data` volume.
