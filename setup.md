# Set up dstack in Pi

Use Pi 1.7.0 or newer and a local dstack checkout. Set the path to the **dstack directory containing `package.json`**, then switch to the project or worktree where you want to use Pi.

```sh
DSTACK_DIR="/absolute/path/to/dstack"
cd /absolute/path/to/project
```

## Load dstack

Choose one option.

| Scope | Command |
| --- | --- |
| This session | `pi -e "$DSTACK_DIR"` |
| All projects | `pi install "$DSTACK_DIR"` then `pi` |
| This project | `pi install -l "$DSTACK_DIR"` then `pi` |

For project scope, review the project's `.pi` configuration before granting trust. Pi loads project packages after trust is granted. The checkout supplies the extension, skills, and prompts directly. Pointing `-e` at the extension file alone leaves out the bundled skills and prompts.

## Verify

In a fresh Pi process, run `/sdlc`, then check command completion for **`/brief`, `/do`, and `/ratify`**. For one-session setup, include `-e "$DSTACK_DIR"` each time you launch. These checks require no model call.

## Repair an existing setup

- **Dstack is missing.** Check the `packages` array in `~/.pi/agent/settings.json` (or your custom agent directory) and the target project's `.pi/settings.json`. Resolve relative paths from the directory containing that settings file. Replace any old `workflows/sdlc` path with the absolute path to the dstack checkout. For a package object, update its `source` and check that its filters still use current paths. Keep unrelated entries.
- **`/sdlc` works but the prompts are missing.** With `-e`, pass the package directory. With a saved install, omit `--no-prompt-templates` and inspect both scopes for a dstack object with `"prompts": []`. Remove that field to enable all three bundled prompts. A trusted project entry for the same checkout can override personal settings.
- **A command has the wrong description.** Check for a template or extension with the same command name. Use `pi config` for personal resources or `pi config -l` for project resources. Restart Pi after changes.

[Pi package and filter reference](https://docs.pi.dev/latest/packages)

## Subagent setup

```sh
pi install npm:pi-subagents@0.90.0
```

Use `-l` for project scope. Start a fresh Pi session with dstack loaded and run `/sdlc agents` and `/subagents-doctor`. To verify a real child launch with your configured model, run `/run dstack-review State the project directory. Do not edit files.` [Profile and model guidance](pi/compatibility.md)

## Linear MCP setup

```sh
pi mcp add linear --url https://mcp.linear.app/mcp/readonly
pi mcp login linear
```

If `linear` is already configured, inspect it with `pi mcp list` before adding an entry. Restart Pi and check `/mcp`.

## Observability

Follow the separate guides for [Pi Observe](observability/pi-observe/README.md) and [MLflow](observability/mlflow/README.md). For existing installs, update old `pi-observe/…` and `mlflow/…` package paths in the owning settings file to their equivalents under `observability/`. Update any old MLflow paths in subagent extension lists too.
