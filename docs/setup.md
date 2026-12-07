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

## One session with `-e`

```sh
cd /absolute/path/to/your/project
pi -e "$DSTACK_DIR"
```

Pass the **dstack root**, not `pi/extensions/jasondeutsch-sdlc.ts`. Loading the directory includes the SDLC extension and the packaged skills. The flag applies only to this invocation and does not add SDLC to Pi settings. Use it again for another session, including a session launched inside a different worktree.

## Load automatically with plain `pi`

For all projects, run the following. Pi adds the local package to your personal `settings.json` and preserves other settings. The settings directory defaults to `~/.pi/agent` and can be set with `PI_CODING_AGENT_DIR`. Pi may store the package path relative to the settings file, so keep the checkout at a stable location.

```sh
pi install "$DSTACK_DIR"
pi list
```

For one project, use project scope instead. Review the project's `.pi` configuration before approving trust.

```sh
cd /absolute/path/to/your/project
pi install -l "$DSTACK_DIR"
pi list
```

Pi reads project settings after you grant trust. To edit settings directly, add the literal absolute path to the existing `packages` array in the selected scope (`~/.pi/agent/settings.json` or your custom agent directory for personal scope, `.pi/settings.json` for project scope). The following shows the package entry in an otherwise empty settings file. Keep other entries and avoid adding the same checkout twice.

```json
{
  "packages": ["/absolute/path/to/dstack"]
}
```

[Pi package management and resource filters](https://docs.pi.dev/latest/packages)

## Verify the session

Close any Pi process that was open during setup, then launch `pi` from the target project or worktree. Check the following in that fresh session.

| Check | Expected result |
| --- | --- |
| `/sdlc` | Displays the dstack guide. |
| `/sdlc skills dstack` | Lists the five dstack skills. |
| Slash-command completion | Lists `/brief`, `/do`, and `/ratify` with their prompt descriptions. Type the prefixes to check without submitting a prompt. |
| `/sdlc agents` | Reports whether the optional delegation interface is registered. See [subagent setup](#subagent-setup) to verify an actual child run. |

`pi list` confirms which packages are configured. Use the checks above to confirm what the fresh session loaded.

### If a resource is missing

- **The whole package is missing.** Check `pi list`, the settings file for the intended scope, and project trust. Resolve a relative package path from the settings file's directory. If the checkout moved, replace that package's old path while preserving any resource filters and unrelated settings.
- **The SDLC guide works but prompts are missing.** Inspect the dstack entry in both settings scopes if present. A filtered entry with `"prompts": []` disables all bundled prompts. If you want all bundled prompts, remove the `prompts` field from that entry. If you want a subset, include only those paths from the [package manifest](../package.json) in the filter. Use `pi config` to inspect resource selection in the relevant scope. If two resources claim the same command, keep the one you intend to use by disabling the other in Pi's resource configuration or renaming your own template. Restart Pi and check completion again.
- **Observability is missing after an update.** See [moved observability packages](#moved-observability-packages). The root package and observability packages have separate registrations.

To remove the package, run `pi remove "$DSTACK_DIR"` for personal scope or `pi remove -l "$DSTACK_DIR"` from the project for project scope.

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

After `/sdlc agents` confirms registration, verify that a child can run and return a result. This launches the packaged review profile without a parent model call. The child uses the resolved model and requires working provider authentication.

```text
/run dstack-review State the project directory and one top-level file. Do not edit any files.
```

See [manual delegation](../README.md#manual-delegation-without-a-parent-model-call) for more examples.

Nested delegation requires an explicitly authorized coordinator profile with `subagent` in its tool contract or `allowNestedSubagents: true`; a strict allowlist must also include `contact_supervisor` for questions to its parent. The default depth limit supports parent → coordinator → worker. Ordinary builtin workers/delegates do not automatically receive fanout authority. See the installed agents/workflows guides before adding a project coordinator profile. Direct SDLC commands run their method in the current session. Use the packaged stage profiles for delegated assignments.

See [profile skills](../README.md#profile-skills) for the packaged skill lists and how to customize them in Pi settings or in the profile definitions.

### Migration from the previous backend

The SDLC package no longer loads its former persistent-subagents adapter. Restart Pi to end the old extension runtime. Preserve results from any still-needed old runs before stopping them through their original backend. Old `.dependencies/` files are ignored and not loaded; remove them only after confirming no run or evidence needs them. Remove any separately installed old backend declaration from Pi settings if one was added manually. Do not delete session history as an installation step.

The engineering methods, assignment contracts, worktree helper, and task-record helper remain SDLC resources. Only child execution changes. See [delegation usage](../README.md#subagents-pi-subagents).

## Local MLflow tracing

Use [local MLflow](../observability/mlflow/README.md) to run the tracking server independently with Docker Compose. Enable tracing only for the Pi sessions you want to record.

## Moved observability packages

In each scope where these packages are registered, replace the obsolete entry in that scope's `settings.json`. Relative paths are resolved from the directory containing the settings file. Check that each new directory exists, then use its literal absolute path. Keep any resource filters and unrelated entries.

| Former path | New path |
| --- | --- |
| `pi-observe/pi-observe-extension` | [`observability/pi-observe/pi-observe-extension`](../observability/pi-observe/pi-observe-extension/) |
| `mlflow/pi-tracing-extension` | [`observability/mlflow/pi-tracing-extension`](../observability/mlflow/pi-tracing-extension/) |

For MLflow, run `npm ci --prefix "$DSTACK_DIR/observability/mlflow/pi-tracing-extension"` to install the tracing dependency. Update old MLflow extension paths in `subagents.defaultSubagentOnlyExtensions` and any profile-specific `subagentOnlyExtensions`. Start a fresh Pi session and follow the verification steps in the [Pi Observe](../observability/pi-observe/README.md#quick-start) or [MLflow](../observability/mlflow/README.md) guide.

## Existing installation path

If a package entry points to an obsolete `workflows/sdlc` directory, replace its path with the current dstack checkout root in the owning settings file. Preserve any package filters you still want. If the root checkout is already registered in that scope, remove the redundant obsolete entry. Start a fresh Pi session and repeat the [session checks](#verify-the-session).
