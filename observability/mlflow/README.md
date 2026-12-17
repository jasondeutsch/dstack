# Local MLflow

Start MLflow:

```sh
docker compose -p dstack-mlflow -f observability/mlflow/compose.yaml up -d
```

For Claude Code, see [session tracing and configuration](../../claude/README.md#observability). Both harnesses use this server and the repository/branch experiment convention.

## Pi tracing

The [dstack extension installer](../../pi/setup.md#install-the-pi-extensions) includes MLflow tracing. To install only the tracing extension, run this from the dstack checkout root:

```sh
npm ci --prefix observability/mlflow/pi-tracing-extension
pi install "$PWD/observability/mlflow/pi-tracing-extension"
```

If you previously installed `npm:@desek/pi-mlflow-tracing@0.1.0`, remove that Pi package from the scope where you installed it to avoid duplicate conversation traces. The dstack extension uses the same trace builder and exporter.

Start a fresh Pi process from the project or worktree to trace. The installed tracing extension is enabled by default.

```sh
pi
```

The automatic experiment name is `repo/branch`, such as `payments/feature/refunds`. Dstack uses the GitHub `origin` name when available and the local repository name otherwise. A detached checkout uses its short commit ID. Outside Git, the name is `workspace/<directory>`, such as `workspace/pragma`. Pi resolves the name for the workspace being traced, including delegated work in a different checkout.

Run `PI_MLFLOW_EXPERIMENT=my-project pi` to override the experiment name. An override of `Default` uses the automatic contextual name. Use `PI_MLFLOW_ENABLE=0 pi` to turn tracing off even when an experiment is configured.

After a reply, open [local MLflow](http://127.0.0.1:5500), select the experiment, then open **Traces**. A conversation trace is named `<repo> / <agent>`, for example `llm-gateway / parent`. Outside Git, the working directory name is used for the trace label. Pi’s `/new` starts a new trace session. Clear any existing session filter to see it. Conversation traces include prompts, responses, and tool inputs and outputs.

If you set `DSTACK_MLFLOW_PORT` when starting Compose, set `PI_MLFLOW_TRACKING_URI` to the matching local URL before starting Pi. The ingest endpoint defaults to `/v1/traces` on that URL. The extension creates a missing experiment on the local server when it first exports a trace. If the name belongs to a deleted experiment, restore it in MLflow or start Pi with a different name.

If no trace appears, check `pi list` for the tracing package, confirm `npm ci` completed in the extension directory, and run `curl -fsS "${PI_MLFLOW_TRACKING_URI:-http://127.0.0.1:5500}/health"`. Open the same tracking server and experiment that Pi is configured to use. Check Pi startup for extension load errors, especially after moving the checkout.

## Trace subagents

With [pi-subagents](../../pi/setup.md#subagent-setup), add the tracing extension's absolute file path to `subagents.defaultSubagentOnlyExtensions` in your Pi user settings or project `.pi/settings.json`. Keep the other entries in your list.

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

Each conversation is grouped by its Pi session ID. Child traces use the child's repository and profile, for example `payments / dstack-build`. A delegation record uses the same name with `/ delegation` appended and is grouped under the child's session. Conversation traces and delegation records support these MLflow filters:

| Tag | Value |
| --- | --- |
| `pi.repo` | Local Git repository name |
| `pi.repo_id` | Local repository identifier shared by its linked worktrees |
| `pi.worktree` | Worktree directory name |
| `pi.workspace` | Working directory name outside Git |
| `pi.agent_role` | Profile name, `child` when only the child runtime is identified, or `parent` for the main session |

Delegation records also carry these tags:

| Tag | Value |
| --- | --- |
| `pi.parent_session_id` | Pi session that launched the child |
| `pi.child_session_id` | Pi session that ran the child |
| `pi.run_id` | Delegation ID assigned by pi-subagents |
| `pi.execution_mode` | `foreground` or `background` |
| `pi.task_id` | Structured task ID, when supplied by the delegation event |

To filter by repository, use ``tag.`pi.repo` = 'payments'``. To see a session's delegations, use ``tag.`pi.parent_session_id` = 'SESSION_ID'``. Open a trace ending in `/ delegation` and use its child session ID to find the child's conversation. A delegation record requires a saved child session. The parent observes background runs for up to one hour while Pi is open. A detached child can still send its own conversation traces after the parent exits, although Pi may exit before recording the relationship.

## Stop MLflow

```sh
docker compose -p dstack-mlflow -f observability/mlflow/compose.yaml down
```

Stopping MLflow preserves traces in the `dstack-mlflow_data` volume.
