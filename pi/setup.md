# Set up dstack in Pi

Use Pi 1.7.0 or newer and a local dstack checkout. Set the path to the **dstack directory containing `package.json`**, then switch to the project or worktree where you want to use Pi.

```sh
DSTACK_DIR="/absolute/path/to/dstack"
cd /absolute/path/to/project
```

## Install the Pi extensions

From the project or worktree where you use Pi, run:

```sh
"$DSTACK_DIR/pi/install-ext.sh"
```

Add `-l` to install for the current project. For a new project, review its `.pi` configuration and use `-l --approve` to grant Pi trust during installation. The installer prepares the MLflow extension’s npm dependencies and registers the dstack package, pi-subagents, MLflow tracing, and [`@agnishc/edb-context-viewer`](https://pi.dev/packages/%40agnishc/edb-context-viewer). Installations use Pi’s normal user or project scope. In a fresh Pi session, run `/context` to inspect the system prompt, tools, messages, and estimated token usage. [MLflow tracing](../observability/mlflow/README.md) sends traces to the local server when the extension is loaded. Set `PI_MLFLOW_ENABLE=0` to disable it.

## Load only dstack

Choose one option to load the core package by itself.

| Scope | Command |
| --- | --- |
| This session | `pi -e "$DSTACK_DIR"` |
| All projects | `pi install "$DSTACK_DIR"` then `pi` |
| This project | `pi install -l "$DSTACK_DIR"` then `pi` |

For project scope, review the project's `.pi` configuration before granting trust. Pi loads project packages after trust is granted. The checkout supplies the extension, skills, and prompts directly. Pointing `-e` at the extension file alone leaves out the bundled skills and prompts.

## Prompt templates

The dstack package loads `/brief`, `/do`, and `/ratify` automatically. To load just the templates for one session, run:

```sh
pi --prompt-template "$DSTACK_DIR/prompts/brief.md" \
   --prompt-template "$DSTACK_DIR/prompts/do.md" \
   --prompt-template "$DSTACK_DIR/prompts/ratify.md"
```

For persistent template-only setup, merge the file paths into the top-level `prompts` array in `~/.pi/agent/settings.json` or the trusted project's `.pi/settings.json`. Use literal absolute paths and keep any existing entries. If you use a custom Pi agent directory, edit its `settings.json` instead.

```json
{
  "prompts": [
    "/absolute/path/to/dstack/prompts/brief.md",
    "/absolute/path/to/dstack/prompts/do.md",
    "/absolute/path/to/dstack/prompts/ratify.md"
  ]
}
```

### Use the commands

Pi uses each template's filename as its slash command. Type `/` to find them in command completion. Text after the command is substituted for `$@` in the template.

```text
/brief When should we use CQRS?
/ratify This service uses PostgreSQL.
/do Summarize the checks that ran.
```

[Prompt Templates in Pi](https://docs.pi.dev/latest/prompt-templates) · [Pi settings reference](https://docs.pi.dev/latest/settings#resources)

## Verify

In a fresh Pi process, check command completion for **`/brief`, `/do`, and `/ratify`**. If you loaded the full dstack package, also run `/sdlc` to confirm the extension loaded. After using the installer, run `/context` to verify the context viewer. Repeat any one-session flags on the next launch. These checks require no model call.

## Repair an existing setup

- **Dstack is missing.** Check the `packages` array in `~/.pi/agent/settings.json` (or your custom agent directory) and the target project's `.pi/settings.json`. Resolve relative paths from the directory containing that settings file. Replace any old `workflows/sdlc` path with the absolute path to the dstack checkout. For a package object, update its `source` and check that its filters still use current paths. Keep unrelated entries.
- **`/sdlc` works but the prompts are missing.** With `-e`, pass the package directory. With a saved install, omit `--no-prompt-templates` and inspect both scopes for a dstack object with `"prompts": []`. Remove that field to enable all three bundled prompts. A trusted project entry for the same checkout can override personal settings.
- **A command has the wrong description.** Check for a template or extension with the same command name. Use `pi config` for personal resources or `pi config -l` for project resources. Restart Pi after changes.

[Pi package and filter reference](https://docs.pi.dev/latest/packages)

## Subagent setup

The extension installer includes pi-subagents. To install it separately, run:

```sh
pi install npm:pi-subagents
```

Use `-l` for project scope. Start a fresh Pi session with dstack loaded and run `/sdlc agents` and `/subagents-doctor`. To verify a real child launch with your configured model, run `/run dstack-review State the project directory. Do not edit files.` [Profile and model guidance](compatibility.md)

## Linear MCP setup

```sh
pi mcp add linear --url https://mcp.linear.app/mcp/readonly
pi mcp login linear
```

If `linear` is already configured, inspect it with `pi mcp list` before adding an entry. Restart Pi and check `/mcp`.

## Observability

Follow the [MLflow setup guide](../observability/mlflow/README.md) for session tracing. For existing installs, update older MLflow extension paths in Pi settings and subagent extension lists.

If an earlier installation registered the retired Pi Observe capture extension, remove that package registration from the same scope in which it was installed. For example, run:

```sh
pi remove "$DSTACK_DIR/observability/pi-observe/pi-observe-extension"
```

Add `-l` for a project installation. Remove older observer paths from subagent extension lists if still present. Historical journals and the separately installed viewer binary can be retained for archival access.
