# Setup

Requires macOS, Node.js 22.19+, Git, and an installed/authenticated Pi coding agent. This package was validated with Pi 1.0.3. It does not install a provider, select a model, or change credentials. Use your usual Pi setup first.

## Prepare SDLC

Point `SDLC_DIR` at this repository's SDLC directory. Replace the example path with your checkout location:

```sh
export SDLC_DIR="/absolute/path/to/ai-eng/workflows/sdlc"
cd "$SDLC_DIR"
npm run check
```

No `npm install`, build step, or separate skill installation is required. The five dstack wrapper skills in `skills/dstack/` are included automatically, together with their upstream methods. Pi loads the extensions and skills together from this directory's package manifest. Delegation requires the [subagent setup below](#subagent-setup); the other engineering commands work without it.

Choose either launch option below. Start Pi **inside the project or worktree you intend to work on**; `SDLC_DIR` identifies the toolkit, not the working directory.

## One session with `-e`

```sh
cd /absolute/path/to/your/project
pi -e "$SDLC_DIR"
```

Pass the **SDLC directory**, not `extensions/jasondeutsch-sdlc.ts`. Loading the directory includes both extensions and the packaged skills. The flag applies only to this invocation and does not add SDLC to Pi settings. Use it again for another session, including a session launched inside a different worktree.

## Load automatically with plain `pi`

Configure SDLC once:

```sh
pi install "$SDLC_DIR"
pi list
```

Then start Pi from any project or worktree:

```sh
cd /absolute/path/to/your/project
pi
```

`pi install` records the absolute local package path in personal Pi settings, normally `~/.pi/agent/settings.json`. It loads from the checkout without copying it. The existing skills and both extensions load automatically; separate skill paths or `-e` flags are unnecessary.

### Static settings configuration

Instead of `pi install`, add the absolute SDLC directory to the `packages` array in `~/.pi/agent/settings.json` (or the settings file under your custom `PI_CODING_AGENT_DIR`):

```json
{
  "packages": [
    "/absolute/path/to/ai-eng/workflows/sdlc"
  ]
}
```

Merge that entry into existing settings; retain other packages and configuration. Use a literal absolute path in JSON, not the shell variable `$SDLC_DIR`. This is the same package declaration that `pi install` manages. Restart Pi, or run `/reload` in an existing session, then launch plain `pi` from your project.

For project-only configuration, put the same declaration in the project's `.pi/settings.json`, or run `pi install -l "$SDLC_DIR"` from that project. Pi loads project declarations after project trust is granted. Personal configuration makes SDLC available across projects and new worktrees.

## Verify the session

In Pi, enter:

```text
/sdlc
/sdlc skills dstack
/sdlc agents
```

The extension list should identify the main entry as `jasondeutsch-sdlc.ts`. The guide, five dstack skills, and backend status should appear. `/operator` and the spec/plan/build/review commands use those wrappers; supporting skill selection happens within the assignment. Existing installations need only `/reload` after updating this checkout. `/operator`, `/swarm`, and `/arena` show usage when entered without arguments. `/sdlc agents` reports whether badlogic is set up; `/subagent` is available after its setup. Command conflicts are reported at startup and in `/sdlc help`.

To remove the persistent package declaration, run `pi remove "$SDLC_DIR"`. Project files and worktrees are unaffected. No Factory/Fabric services or provider configuration are involved in either launch option.

## Project configuration

Use the packaged `context-engineering` skill to assess project context; see [context and continuing work](README.md#context-and-continuing-work). Keep existing project instructions. Optionally merge verified facts from [AGENTS.md.template](templates/AGENTS.md.template). Do not overwrite an existing AGENTS.md. Use the shared [work contracts](README.md#shared-work-contracts) for briefs, specifications, plans, tasks, assignments, and results. Assignments may be inline or referenced Markdown; no schema tooling is required. Choose your own task document names; the [usage guide](README.md) gives explicit scoped prompts. Start new substantial work with `/operator`; it manages the task worktree lifecycle. For continuation, launch Pi inside that task worktree and name the existing artifacts. See [task workspace behavior](README.md#task-worktree-lifecycle).

The operator task-record helper, swarm/arena workspace helper, worktree-status, and CI helpers require Python 3.10+; CI diagnostics also requires an operator-configured GitHub CLI. Project verification needs the project's own runtime and checks. Upstream skill helpers may require additional tools; read the selected skill before running its scripts. Vendoring is not permission to install dependencies or execute every helper.

## Linear MCP setup

Pi 1.0.3 includes native Streamable HTTP MCP and OAuth support. No MCP adapter extension, API key, or additional npm package is required. Configure the official Linear server once on each machine:

```sh
pi mcp add linear --url https://mcp.linear.app/mcp/readonly
pi mcp login linear
pi mcp list
```

The login command opens the browser for account authorization. Select the intended work account and team access. Pi stores the server in the user-level `~/.pi/agent/mcp.json` and manages OAuth credentials separately in `~/.pi/agent/mcp-auth.json`. Keep both local; do not commit credentials. If a `linear` entry already exists, inspect it with `/mcp` before changing it. A trusted project's `.pi/mcp.json` may override a user-level entry of the same name.

[Linear's read-only endpoint](https://linear.app/docs/mcp) exposes retrieval tools without issue mutations. This is the default for importing engineering context. Configure a separate read-write connection only when remote updates are required and authorized.

For static configuration, merge the `linear` entry from [mcp.linear.json](configs/pi/mcp.linear.json) into the existing user MCP file. Do not overwrite other servers. This template is included in the SDLC package but is not loaded automatically: personal service connections remain separate from the extension. The default native tool exposure is codemode; Pi discovers and calls the server tools through its built-in MCP support.

Start Pi in the target project with SDLC loaded, or run `/reload` in an existing session. Verify access with:

```text
/mcp
/skill:linear-context Retrieve ENG-123. Return its canonical URL, description, and relevant acceptance criteria. Do not change Linear.
```

Replace ENG-123 with an accessible issue. Then use `/operator` to prepare a specification or execution assignment from the retrieved context. `linear-context` is already loaded by the SDLC package.

If the server needs sign-in, use `/mcp login linear`. For connection errors, inspect `/mcp` and `pi mcp list`; verify that the correct account/workspace is authorized. An installed third-party extension that owns `/mcp` replaces Pi's native session MCP support; avoid configuring two MCP implementations for this setup. A Markdown issue export remains usable while access is unavailable.

The repository validates configuration and skill loading without authenticating to a personal workspace. Account authorization and a real issue read complete the connection check on the destination machine.

## Subagent setup

Requires `tmux` and `pi` on PATH, plus the existing Pi credentials. Install tmux using your normal machine provisioning if absent; this package does not install system software. From the SDLC directory, before launching Pi with either option:

```sh
cd "$SDLC_DIR"
npm run setup:subagents
npm run check:subagents
```

Reload Pi. `/subagent` should now appear, and the package adds its native `subagent` executable to the **current Pi process's PATH**. No global symlink, extra `pi install`, or personal settings edit is needed. Do not separately install another copy of badlogic's extension alongside this adapter.

Setup fetches [badlogic/pi-subagent](https://github.com/badlogic/pi-subagent) into ignored `.dependencies/pi-subagent`, selects the internally reviewed revision, and checks the source hashes recorded in [dependencies.json](dependencies.json). It does not update automatically or replace an existing checkout. If integrity checking fails, inspect local changes before moving that checkout aside and running setup again.

At the reviewed revision, upstream supplies no license file or package license declaration. Its source is fetched locally by the setup command. Run setup on each machine; it requires network access once. If the backend is missing, other commands remain available and Pi displays a setup reminder.

Use the [subagent examples](README.md#subagents-badlogic). The CLI is upstream's `subagent.ts`, exposed through a local link at `.dependencies/bin/subagent`, not a role-aware wrapper. Use native --tools, --cwd, --file, and --prompt options. There is no SDLC --role flag or custom subagent tool. Tool defaults and session lifecycle are badlogic's responsibility.

The setup step is idempotent and checks the native CLI link as well as the source. Do not separately install another copy of badlogic's extension alongside this package. Source loading and isolated tmux fixture sessions were validated with Pi 1.0.3 without model API requests.

Swarm and arena use the same badlogic setup; no extra agent extension is required. See the [parallel engineering examples](README.md#swarm-and-arena).
