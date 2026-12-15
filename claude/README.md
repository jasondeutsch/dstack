# Claude Code support

Claude Code support provides shared skills, prompt commands, four native stage subagents, controller-owned operator dispatch, MLflow tracing, and a Linear delivery backend. Swarm and arena execution adapters are deferred.

## Getting started

Install Claude Code separately and put both `claude` and Node.js 22.19+ on PATH. Choose one installation method; both expose the same namespaced commands and agents.

### Install from a local checkout

From the target project, run:

```sh
DSTACK_DIR="/absolute/path/to/dstack"
bash "$DSTACK_DIR/claude/install.sh"
claude
```

The installer registers the checkout as a local marketplace and installs `dstack@dstack` at user scope. Use `--scope local` for a machine-local installation limited to the current project. Update the checkout with Git and restart Claude; rerunning the installer is safe. The checkout must remain at its registered path.

### Install from GitHub

Without maintaining a checkout, register the GitHub marketplace and install the plugin:

```sh
claude plugin marketplace add jasondeutsch/dstack
claude plugin install dstack@dstack --scope user
```

To update:

```sh
claude plugin marketplace update dstack
claude plugin update dstack@dstack --scope user
```

Restart Claude after an update. Both sources use the marketplace name `dstack`; do not register both at once. To switch sources, uninstall `dstack@dstack`, remove the existing marketplace, and register the desired source. The plugin manifest deliberately omits a fixed version so repository-backed updates can follow Git revisions instead of a manually bumped version.

### Launch with MLflow

The plugin can also be loaded directly from a checkout, without registering a marketplace. The launcher configures native MLflow tracing before the Claude process starts:

```sh
DSTACK_DIR="/absolute/path/to/dstack"
cd /absolute/path/to/project
node "$DSTACK_DIR/claude/launch.ts"
```

For a GitHub-installed plugin, use the current `installPath` for `dstack@dstack` from `claude plugin list --json` as `DSTACK_DIR`; resolve it again after each update. No separate checkout is required.

Use the launcher when dstack-managed parent-session tracing is required; plain `claude` does not configure it automatically. For session-only plugin loading without dstack-managed tracing, use `claude --plugin-dir "$DSTACK_DIR"`.

The [plugin manifest](../.claude-plugin/plugin.json) and [marketplace manifest](../.claude-plugin/marketplace.json) are at the repository root so the package can access shared skills, vendor sources, and rule packs without copying them. Run `claude plugin validate "$DSTACK_DIR"` to check discoverable components, and `claude plugin list` to inspect persistent installations. In Claude Code, use slash-command completion and `/agents` to inspect the available commands and agents.

[Claude Code marketplace documentation](https://code.claude.com/docs/en/plugins/create-marketplace)

| Entry point | Behavior |
| --- | --- |
| `/dstack:operator` | Controller-owned intake, stage dispatch and bounded build–review iteration |
| `/dstack:dstack-operator` | Standalone, agent-driven operator workflow |
| `/dstack:dstack-spec`, `/dstack:dstack-plan` | Draft the specification or plan for approval in the current session |
| `/dstack:dstack-build`, `/dstack:dstack-review` | Build or review an assigned candidate in the current session |
| `/dstack:brief`, `/dstack:do`, `/dstack:ratify` | Apply the shared prompt templates |

For independent review, ask Claude to delegate to the `dstack:dstack-review` subagent in a fresh context. Include the worktree, base, candidate state, acceptance criteria, and the diff and verification evidence paths. Direct skill invocations use the main session's tools and context. The subagent has a read-only tool list.

## Shared workflow and Claude Code packaging

The canonical workflow lives in [dstack skills](../skills/dstack/), [prompt templates](../prompts/), the [source catalog](../config/sources.json), and the [task record contract](../skills/dstack/dstack-operator/references/task-record.md). Package those materials for Claude Code and preserve their relative references, source attribution, and licenses. Keep tool mappings and entry points in the Claude-specific package. The Claude marketplace and installer provide persistent plugin loading; they do not install the Claude runtime or modify project credentials.

| Area | Claude Code support |
| --- | --- |
| Skills and prompts | The plugin discovers the shared stage and specialist skills. Command adapters pass arguments to the canonical prompt templates. |
| Git and task records | Reuse worktree ownership, assignment boundaries, `task.md`, evidence, and handoff conventions. Exchange task state through the existing records so either harness can resume. |
| Verification | Reuse project-owned commands, evidence, and the shared [structural search skill](../skills/structural-search/SKILL.md) with the bundled Go ast-grep rules. |

[Claude Code plugins](https://code.claude.com/docs/en/plugins/overview) · [Claude Code skills](https://code.claude.com/docs/en/skills)

## Subagents, swarm, and arena

The four [Claude subagent definitions](agents/) reuse the same stage methods as the [Pi profiles](../pi/profiles/). Give each child a bounded assignment with its workspace, inputs, authority, stopping point, and result requirements. Each native agent reads its canonical stage skill from the plugin root and follows relevant links on demand. It inherits the parent's model.

| Role | Intended tool access | Expected result |
| --- | --- | --- |
| [Spec](agents/dstack-spec.md) | Read, Grep, Glob, Write, Edit | Draft specification for scope review |
| [Plan](agents/dstack-plan.md) | Read, Grep, Glob, Write, Edit | Implementation plan for approval |
| [Build](agents/dstack-build.md) | Read, Grep, Glob, Write, Edit, Bash | Candidate changes and verification evidence |
| [Review](agents/dstack-review.md) | Read, Grep, Glob | Findings and evidence gaps, tied to the reviewed state |

Run independent review in a fresh context and verify the effective tool restrictions. Claude Code can create isolated worktrees for subagents. Where dstack already assigned a worktree, confirm that the runner operates on that exact workspace. In particular, a fresh clone of the branch does not guarantee access to uncommitted candidate changes.

[Swarm](../skills/swarm/) and [arena](../skills/arena/) can reuse their assignment and integration contracts. A Claude adapter would handle child launches, waiting and cancellation, and collection of results. Verify isolated writers and evidence preservation before enabling parallel execution.

[Claude Code subagents and worktree isolation](https://code.claude.com/docs/en/sub-agents)

## Operator dispatch

The [shared controller](../operator/controller.ts) owns stage selection, task-record routing, workspace checks, and stopping points for both harnesses. Claude Code's UserPromptSubmit hook intercepts the namespaced command before the parent model runs.

```text
/dstack:operator What is ready for implementation?
/dstack:operator --approve=plan Implement the approved task
/dstack:operator --approve=plan continue task-id -- Implement the next approved task
/dstack:operator --stage review Review the current candidate against its acceptance criteria
```

The adapter starts a read-only intake session, validates its structured intent and lifecycle assessment, and dispatches the selected stage and, for authorized builds, a bounded build–review loop in a fresh Claude session in the assigned worktree. An explicit stage bypasses intake. Questions and pending approvals stop at intake. A task record supplies the recorded workspace and comparison base when available; otherwise review receives the tracked working-tree diff against HEAD. Supply `--base <Git ref>` after the stage option when reviewing committed changes without a task record.

The hook consumes the submitted command and displays the result rather than letting the parent start another stage. Spec, plan, and review results explicitly request approval or revisions when human-in-loop is enabled. Claude uses the matching named native stage agent by default inside the fresh CLI process; `--subagent=false` instead executes the generic controller stage in that process. The hook cannot safely enforce the same tool restrictions inside the existing parent session, so neither option executes inline in the interactive parent. To do that, invoke the corresponding stage skill directly, outside controller management. Child sessions do not inherit the parent conversation; put approved decisions and assignment context in the command or shared task record. The controller preserves the parent permission mode when supported. Intake and review expose only read/search tools; a writing stage requires permissions already granted for headless execution. Plan mode blocks writing stages. These are model tool restrictions, not an operating-system sandbox.

For a separate terminal invocation from the assigned worktree:

```sh
node "$DSTACK_DIR/claude/operator.ts" --stage review "Review this candidate"
```

[Claude Code hooks](https://code.claude.com/docs/en/hooks) · [CLI reference](https://code.claude.com/docs/en/cli-reference)

### Operator options

Build continuations return to the operator skill for read-only assessment. A ready candidate is reviewed. With human-in-loop enabled, review findings return to the human; explicitly approve selected repairs with `--approve=review --stage build`. With human-in-loop disabled, the operator adjudicates review findings and redispatches only accepted, in-scope remediation, up to three additional builds by default (`--max_remediations=0..10`). Review-only assignments never dispatch a writer. Delivery remains a separate authorized operation.


Both options default to true and are scoped to one invocation. The [shared approval rules](../skills/dstack/dstack-operator/references/composition.md#controller-approval-options) apply to Claude too. Options precede `--stage` and the assignment.

```text
/dstack:operator --approve=spec --stage plan Draft the plan from the approved spec
/dstack:operator --approve=plan --stage build Execute the approved task
/dstack:operator --approve=operations --stage operations Push the reviewed branch
/dstack:operator --subagent=false --human_in_loop=false --stage build Execute the authorized assignment
```

The controller pauses before a gated dispatch without the matching approval flag. Disabling human-in-loop does not authorize external writes or automatic progression; the controller stops at the applicable checkpoint or remediation limit.

## Observability

Start the shared [MLflow server](../observability/mlflow/README.md) if it is not already running, then use the launcher:

```sh
docker compose -p dstack-mlflow -f "$DSTACK_DIR/observability/mlflow/compose.yaml" up -d
node "$DSTACK_DIR/claude/launch.ts"
```

Claude's native OpenTelemetry trace exporter sends traces to the local MLflow OTLP endpoint. The launcher provisions the same `repo/branch` experiment name used by Pi (or `Default` outside a GitHub repository). Controller sessions and Linear executions configure tracing independently. Native Claude telemetry replaces the separate MLflow tracing plugin for dstack-launched sessions.

| Environment variable | Purpose |
| --- | --- |
| `DSTACK_MLFLOW_TRACKING_URI` | Local tracking URL; defaults to `http://127.0.0.1:5500` |
| `DSTACK_MLFLOW_EXPERIMENT` | Override the experiment name |
| `DSTACK_MLFLOW_ENABLE=0` | Disable tracing |
| `DSTACK_MLFLOW_DETAILS=1` | Opt into detailed prompt and tool telemetry |

The launcher disables tracing with a diagnostic if the local server or experiment is unavailable. Detailed content is disabled by default. Native trace fields differ from Pi-specific trace tags; inspect the Claude traces in MLflow rather than assuming those filters apply.

[MLflow native Claude tracing](https://mlflow.org/blog/claude-otel-tracing/)

## Linear

The [Linear watcher](../linear/README.md) supports per-route harness selection. Set `harness: claude` on a delivery route and provide an authenticated Claude CLI and Node.js on PATH. Delivery and fresh read-only review use the existing task record and candidate integrity checks. The watcher requires structured results before proceeding to publication.

Use Claude Code's [MCP configuration](https://code.claude.com/docs/en/mcp) separately for interactive Linear lookup.

## Remaining rollout

See [issues.md](issues.md) for the prioritized validation work and deferred swarm and arena execution adapters.
