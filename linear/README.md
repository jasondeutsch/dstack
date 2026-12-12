# Linear watcher

One foreground Go process handles one Linear issue. It waits for a matching project and status, applies optional label filters, and evaluates readiness, complexity, and risk. In delivery mode, an admitted issue runs through dstack Operator, independent review, and draft PR publication. The terminal shows the selected issue, run ID, decision, stage progress, and outcome. Start another process for concurrent work.

## Set up

From dstack's `linear/` directory, with Go 1.23+ and Docker Compose:

```sh
cp config.example.yaml config.yaml
docker compose up -d
go build -o dstack-linear ./cmd/dstack-linear
```

### Decision provider

Set `decision.provider`, `model`, `endpoint`, and `api_key_env` under each route. Put the API key in the named environment variable. The decision provider receives the issue title, description, parent summary, comments, blocker summaries, and route repository name.

```yaml
decision:
  provider: openai-compatible
  model: your-model-id
  endpoint: https://your-gateway.example/v1/chat/completions
  api_key_env: PLATFORM_DECISION_API_KEY
```

- `openrouter` uses the Decisions API and defaults to `https://openrouter.ai/api/alpha/decisions`.
- `openai` uses Chat Completions JSON mode and defaults to `https://api.openai.com/v1/chat/completions`.
- `openai-compatible` uses the same Chat Completions format at an explicitly configured endpoint.

For OpenRouter and OpenAI, the default key variable is `DSTACK_DECISIONS_API_KEY`. Use a separate variable for the admission key when the coding harness also uses the same provider. The watcher keeps the selected admission key out of the Operator and MCP subprocess environments. Legacy route-level `model` and top-level `decisions_endpoint` still work with OpenRouter.

Every provider's response is validated before the common admission policy runs. The chat providers supply model-estimated probabilities. Use evaluation mode to check a model against representative issues before enabling delivery.

### Linear authentication

The example uses `linear_auth: mcp`. On the work machine, with Node.js and npm available, run:

```sh
./dstack-linear login
```

Approve the intended workspace and teams in the browser. Choose read-only access for evaluation or read-write access if the watcher will post comments or change statuses. The official Linear MCP authorize flow uses your existing account. The transport keeps its credential in the private, Git-ignored `.mcp-auth/` directory next to the config. `watch` and `resume` reuse that directory. [Linear MCP documentation](https://linear.app/docs/mcp)

Existing GraphQL credentials can still be used with `linear_auth: api_key` and `DSTACK_LINEAR_API_KEY`, or with `linear_auth: oauth` and `DSTACK_LINEAR_CLIENT_ID` plus `DSTACK_LINEAR_CLIENT_SECRET`. The latter uses an existing app's client credentials. Its `linear_oauth_scopes` setting must include `read` and, for configured writes, `issues:create` or `comments:create` as applicable. [Linear OAuth documentation](https://linear.app/developers/oauth-2-0-authentication#client-credentials-tokens)

Edit `config.yaml` with the project, team, and issue status names shown in Linear. The watcher resolves them to IDs at startup. Names are case-insensitive, and status names allow spacing differences such as `todo` for **To Do**. UUIDs still work. Every configured filter must match, and one matching value per list is enough. When `teams` is omitted, status names are checked across the visible teams. Optional labels use UUIDs.

For each outcome, configure comments and status transitions independently. Use a team name as the key in `status_by_team` and that team's destination status name as the value. Relative paths resolve from the config file.

```sh
./dstack-linear watch platform
./dstack-linear resume <run-id>
```

Use `-config /path/to/config.yaml` before the subcommand to select a different configuration. All concurrent watchers on the same machine must share the same local Valkey instance and OS user.

## Evaluation and delivery

The example starts in `evaluate` mode. This reports the verdict and exits without Linear writes or Operator execution. Evaluation records have an `eval-` prefix, so a later delivery can still pick up the issue. The model defaults shown in the example are configurable. Admission requires that all three passing labels are selected and meet the configured minimum probability.

Set a route to `deliver` to authorize the headless Operator run, one candidate commit in the dedicated worktree, and draft PR publication. Configure the GitHub repository, local Git checkout, and remote base branch. Delivery requires Git with GitHub HTTPS credentials and a configured author identity, and an authenticated GitHub CLI. Select the route harness (defaults to `pi`):

```yaml
harness: claude
```

Pi routes require Pi 1.7+. Claude routes require an authenticated Claude Code executable and Node.js 22.19+ on PATH, and use the [Claude launcher](../claude/README.md). The selected harness uses its configured model and runs with the launch user's permissions. Claude delivery preauthorizes the assigned build tools in the dedicated worktree and limits review to read/search tools. Use a trusted checkout and eligibility filters controlled by people authorized to queue work. Provide the project dependencies needed for verification. The watcher excludes its Linear and decision API keys from the coding-agent subprocess environment.

The watcher writes the branch as `dstack/linear-<issue-uuid>` and retains the task record and worktree. It runs review in a fresh read-only session with the selected harness, checks that the reviewed candidate is still intact, and rechecks Linear eligibility and the GitHub base before publication. Delivery ends at the draft PR. Configured Linear actions can mark it in review and post its URL and verification summary.

## Resume

Valkey persists the issue claim, decision, checkpoints, and publication outcome. Ctrl-C stops the active run. Resume uses the run ID printed in the terminal to recover the worktree, known PR, and any outstanding Linear writes. The route and destinations are captured at claim time. A manually changed Linear status is surfaced for reconciliation. An issue sent to triage or marked blocked is handed back to the human and consumes the invocation. Completed records are retained, so an eligible issue with a completed delivery record is skipped by subsequent watchers.

Use `docker compose stop` to stop the store while preserving run records. The named volume contains issue snapshots and should be treated as private project data.
