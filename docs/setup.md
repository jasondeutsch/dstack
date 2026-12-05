# Setup

Requires macOS, Node.js 22.19+, Git, and an installed/authenticated Pi coding agent version 1.7.0 or newer. It does not install a provider, select a model, or change credentials. Use your usual Pi setup first.

## Prepare dstack

Point `DSTACK_DIR` at this repository's root directory. Replace the example path with your checkout location:

```sh
export DSTACK_DIR="/absolute/path/to/dstack"
cd "$DSTACK_DIR"
npm run check
```

No `npm install`, build step, or separate skill installation is required. The five dstack wrapper skills in `skills/dstack/` are included automatically, together with their upstream methods. Pi loads the extensions and skills together from this root package manifest. Delegation requires the [subagent setup below](#subagent-setup); the other engineering commands work without it.

Start Pi **inside the project or worktree you intend to work on**. `DSTACK_DIR` identifies the toolkit checkout.

## Configure an existing Pi installation

Run [setup-pi.py](../scripts/setup-pi.py) with Python 3.10 or newer from the project where you use Pi. Preview first, then repeat without `--dry-run` to apply the same planned changes.

```sh
python3 "$DSTACK_DIR/scripts/setup-pi.py" --dry-run
python3 "$DSTACK_DIR/scripts/setup-pi.py"
```

The default is personal configuration under `~/.pi/agent`, or the directory selected by `PI_CODING_AGENT_DIR`. Use `--scope project` to write only the project's `.pi` settings. Use `--project-dir /absolute/path/to/project` to inspect or target a different project. Pi applies project settings after trust is granted.

- `--with-subagents` registers the reviewed pi-subagents package release. Pi resolves a missing backend on startup or reload.
- `--with-linear` adds the read-only Linear endpoint. Use `/mcp login linear` in Pi to authorize it when needed.

Dry run prints every affected path, the JSON values that would be added (or the complete JSON for a new file), and the resulting dstack configuration. It creates no files and runs no Pi commands. Apply preserves existing settings, package filters, and MCP entries. Existing files may be reformatted as JSON when an entry is added. Repeat the command safely to check for missing entries.

Setup checks personal and selected project prompt files and the packages it can inspect locally. It keeps an existing command when it finds a name collision. If an existing package cannot be inspected, setup leaves dstack's bundled prompts disabled for a new registration. Use `pi config` to select prompts after resolving collisions. Restart Pi or run `/reload` to load the applied changes.

## One session with `-e`

```sh
cd /absolute/path/to/your/project
pi -e "$DSTACK_DIR"
```

Pass the **dstack root**, not `pi/extensions/jasondeutsch-sdlc.ts`. Loading the directory includes the SDLC extension and the packaged skills. The flag applies only to this invocation and does not add SDLC to Pi settings. Use it again for another session, including a session launched inside a different worktree.

## Load automatically with plain `pi`

Configure SDLC once:

```sh
pi install "$DSTACK_DIR"
pi list
```

Then start Pi from any project or worktree:

```sh
cd /absolute/path/to/your/project
pi
```

`pi install` records the absolute local package path in personal Pi settings, normally `~/.pi/agent/settings.json`. Pi loads the skills, SDLC extension, and declared prompt templates from the checkout.

### Static settings configuration

Instead of `pi install`, add the absolute dstack root to the `packages` array in `~/.pi/agent/settings.json` (or the settings file under your custom `PI_CODING_AGENT_DIR`):

```json
{
  "packages": [
    "/absolute/path/to/dstack"
  ]
}
```

Merge that entry into existing settings; retain other packages and configuration. Use a literal absolute path in JSON, not the shell variable `$DSTACK_DIR`. This is the same package declaration that `pi install` manages. Restart Pi, or run `/reload` in an existing session, then launch plain `pi` from your project.

For project-only configuration, put the same declaration in the project's `.pi/settings.json`, or run `pi install -l "$DSTACK_DIR"` from that project. Pi loads project declarations after project trust is granted. Personal configuration makes SDLC available across projects and new worktrees.

## Verify the session

In Pi, enter:

```text
/sdlc
/sdlc skills dstack
/sdlc agents
```

The extension list should identify the main entry as `jasondeutsch-sdlc.ts`. The guide, five dstack skills, and backend status should appear. `/operator` and the spec/plan/build/review commands use those wrappers; supporting skill selection happens within the assignment. Existing installations need only `/reload` after updating this checkout. `/operator`, `/swarm`, and `/arena` show usage when entered without arguments. `/sdlc agents` reports whether a delegation interface is registered; `/subagents-fleet` is available after backend installation. Command conflicts are reported at startup and in `/sdlc help`.

To remove the persistent package declaration, run `pi remove "$DSTACK_DIR"`. Project files and worktrees are unaffected. Neither launch option changes provider configuration.

## Project configuration

Use the packaged `context-engineering` skill to assess project context; see [context and continuing work](../README.md#context-and-continuing-work). Keep existing project instructions. Optionally merge verified facts from [AGENTS.md.template](examples/AGENTS.md.template). Do not overwrite an existing AGENTS.md. Use the shared [work contracts](../README.md#shared-work-contracts) for briefs, specifications, plans, tasks, assignments, and results. Assignments may be inline or referenced Markdown; no schema tooling is required. New artifacts default to `.tasks/<task-id>/`, resolved before drafting; respect explicitly designated paths and existing project conventions. Choose only the task documents needed for the work; the [usage guide](../README.md) gives explicit scoped prompts. Start new substantial work with `/operator`; it manages the task worktree lifecycle. For continuation, launch Pi inside that task worktree and name the existing artifacts. See [task workspace behavior](../README.md#task-worktree-lifecycle).

The operator task-record helper, swarm/arena workspace helper, worktree-status, and CI helpers require Python 3.10+; CI diagnostics also requires an operator-configured GitHub CLI. Project verification needs the project's own runtime and checks. Upstream skill helpers may require additional tools; read the selected skill before running its scripts. Vendoring is not permission to install dependencies or execute every helper.

## Linear MCP setup

Pi 1.7.0+ includes native Streamable HTTP MCP and OAuth support. No MCP adapter extension, API key, or additional npm package is required. Configure the official Linear server once on each machine:

```sh
pi mcp add linear --url https://mcp.linear.app/mcp/readonly
pi mcp login linear
pi mcp list
```

The login command opens the browser for account authorization. Select the intended work account and team access. Pi stores the server in the user-level `~/.pi/agent/mcp.json` and manages OAuth credentials separately in `~/.pi/agent/mcp-auth.json`. Keep both local; do not commit credentials. If a `linear` entry already exists, inspect it with `/mcp` before changing it. A trusted project's `.pi/mcp.json` may override a user-level entry of the same name.

[Linear's read-only endpoint](https://linear.app/docs/mcp) exposes retrieval tools without issue mutations. This is the default for importing engineering context. Configure a separate read-write connection only when remote updates are required and authorized.

For static configuration, merge the `linear` entry from [linear-mcp.json](../pi/config/linear-mcp.json) into the existing user MCP file. Do not overwrite other servers. This template is included in the SDLC package but is not loaded automatically: personal service connections remain separate from the extension. The default native tool exposure is codemode; Pi discovers and calls the server tools through its built-in MCP support.

Start Pi in the target project with SDLC loaded, or run `/reload` in an existing session. Verify access with:

```text
/mcp
/skill:linear-context Retrieve ENG-123. Return its canonical URL, description, and relevant acceptance criteria. Do not change Linear.
```

Replace ENG-123 with an accessible issue. Then use `/operator` to prepare a specification or execution assignment from the retrieved context. `linear-context` is already loaded by the SDLC package.

If the server needs sign-in, use `/mcp login linear`. For connection errors, inspect `/mcp` and `pi mcp list`; verify that the correct account/workspace is authorized. An installed third-party extension that owns `/mcp` replaces Pi's native session MCP support; avoid configuring two MCP implementations for this setup. A Markdown issue export remains usable while access is unavailable.

The repository validates configuration and skill loading without authenticating to a personal workspace. Account authorization and a real issue read complete the connection check on the destination machine.

## Subagent setup

Install the reviewed backend using Pi's native package manager:

```sh
pi install npm:pi-subagents@0.90.0
pi list
```

The backend is an independent Pi package. SDLC loads its engineering skills; Pi loads pi-subagents' extension, skills, prompts, and agent profiles, including the four stage profiles packaged with dstack. No SDLC backend adapter, tmux dependency, git checkout, or CLI shim is required. Do not load another subagent backend in the same session.

For a single session without personal settings changes, supply both packages:

```sh
cd /absolute/path/to/project
pi -e "$DSTACK_DIR" -e npm:pi-subagents@0.90.0
```

For static personal configuration, merge these package entries into `~/.pi/agent/settings.json`:

```json
{
  "packages": [
    "/absolute/path/to/dstack",
    "npm:pi-subagents@0.90.0"
  ]
}
```

Start a fresh Pi session after installation. Version 0.90.0 may initially expose `subagents_enable` instead of the full subagent tool, depending on the model. The agent uses that activation tool when delegation is assigned. Existing recorded sessions can retain an earlier tool selection; follow the installed configuration guide's activation-recovery instructions if `/reload` does not expose the tools. Avoid changing unrelated personal settings or forcing global eager activation merely to repair one session.

Verify in Pi:

```text
/sdlc agents
/subagents-doctor
/subagents-guide
/subagents-fleet
```

`/sdlc agents` checks registration, not successful child execution. The upstream doctor and a small delegated read-only assignment establish actual readiness. Builtin `worker`, `reviewer`, `scout`, `oracle`, and `delegate` roles are available; inspect their tools/context rules before selecting one. No provider/model is hardcoded by SDLC. For deterministic manual launches, see [manual delegation](../README.md#manual-delegation-without-a-parent-model-call); `/run worker[skill=dstack-plan] <assignment>` starts the child without a parent model dispatch call.

Nested delegation requires an explicitly authorized coordinator profile with `subagent` in its tool contract or `allowNestedSubagents: true`; a strict allowlist must also include `contact_supervisor` for questions to its parent. The default depth limit supports parent → coordinator → worker. Ordinary builtin workers/delegates do not automatically receive fanout authority. See the installed agents/workflows guides before adding a project coordinator profile. Direct SDLC commands run their method in the current session. Use the packaged stage profiles for delegated assignments.

See [profile skills](../README.md#profile-skills) for the packaged skill lists and how to customize them in Pi settings or in the profile definitions.

### Migration from the previous backend

The SDLC package no longer loads its former persistent-subagents adapter. Restart Pi to end the old extension runtime. Preserve results from any still-needed old runs before stopping them through their original backend. Old `.dependencies/` files are ignored and not loaded; remove them only after confirming no run or evidence needs them. Remove any separately installed old backend declaration from Pi settings if one was added manually. Do not delete session history as an installation step.

The engineering methods, assignment contracts, worktree helper, and task-record helper remain SDLC resources. Only child execution changes. See [delegation usage](../README.md#subagents-pi-subagents).

## Local MLflow tracing

Use [local MLflow](../observability/mlflow/README.md) to run the tracking server independently with Docker Compose. Enable tracing only for the Pi sessions you want to record.

## Moved observability packages

If you previously registered Pi Observe or MLflow from a local checkout, remove the former package path with `pi remove` and install the new path from the same checkout. Apply the change in the scope that owns the registration. Update any absolute MLflow path in `subagents.defaultSubagentOnlyExtensions`.

| Former path | New path |
| --- | --- |
| `pi-observe/pi-observe-extension` | [`observability/pi-observe/pi-observe-extension`](../observability/pi-observe/pi-observe-extension/) |
| `mlflow/pi-tracing-extension` | [`observability/mlflow/pi-tracing-extension`](../observability/mlflow/pi-tracing-extension/) |

## Existing installation path

If Pi previously loaded `ai-eng/workflows/sdlc`, remove that exact old package entry with `pi remove /absolute/old/ai-eng/workflows/sdlc`, then run `pi install "$DSTACK_DIR"`. Update any project-local package declarations as well. Keep other packages and credentials. Restart Pi after replacing the path; the old directory no longer exists.
