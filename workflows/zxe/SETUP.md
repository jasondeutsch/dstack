# Set up Human-Led AI Engineering

[Workflow](README.md) · [Pi package and commands](pi/README.md) · [Templates](templates/) · [Other scenarios](../../README.md)

Use Pi directly with the human-led package. It provides the extension, prompt shortcuts, and shared skills together; you do not configure separate skill paths. Factory services and dependencies are not required.

## Pi and project tools

Use an existing Pi installation when available:

```sh
pi --version
pi --help
```

The package is validated with Pi 1.0.3 and Node 22.19+. If Pi is absent, use its [official installer](https://github.com/earendil-works/pi/tree/main/packages/coding-agent#getting-started), follow its PATH instructions, then verify the installed command:

```sh
curl -fsSL https://pi.dev/install.sh -o /tmp/pi-install.sh
sh /tmp/pi-install.sh
```

Do not replace a shared Factory runtime without checking its adapter requirements. Provision the target project's compiler, package manager, checks, and services from its own setup instructions. The optional server and worktree helpers require Python 3.10+; CI diagnostics additionally requires authenticated GitHub CLI. These are operator prerequisites, not tools an assigned agent silently installs.

## Install once for automatic loading

Use your existing ai-eng checkout. On a new machine:

```sh
git clone --branch main https://github.com/jasondeutsch/eng-stack.git ai-eng
cd ai-eng
```

From that checkout:

```sh
export AI_ENG_DIR="$(pwd -P)"
npm --prefix "$AI_ENG_DIR/workflows/zxe/pi" run build
pi install "$AI_ENG_DIR/workflows/zxe/pi"
pi list
```

The build generates a self-contained skills/templates resource directory from canonical root sources. It requires no npm install. `pi install` adds this package to your personal Pi settings (normally `~/.pi/agent/settings.json`), preserving existing configuration. `pi list` should show the absolute package path.

After that, launch **plain `pi`** from any target project or its worktrees:

```sh
cd /absolute/path/to/project
pi
```

The extension, packaged skills, and prompt shortcuts load automatically; no `-e`, individual `--skill` flags, shell alias, or per-worktree package setup is needed. Verify with `/zxe help` inside Pi. Restart an already-running session or run `/reload` after installation.

Keep this checkout at its configured absolute path. If you move it, remove the old entry with `pi remove /old/path/to/ai-eng/workflows/zxe/pi` and install the new path. Rebuild after shared skill/template changes, then restart Pi or use `/reload`.

To try the package without changing Pi settings, start a session with `pi -e "$AI_ENG_DIR/workflows/zxe/pi"` instead. A portable archive can be created with `npm pack` from the package directory and unpacked elsewhere; see [package documentation](pi/README.md). Neither path installs skills globally as separate copies or configures credentials/models.

## Authenticate and inspect availability

Start plain `pi` in the target project. Use `/login` when needed, selecting your provider/model through Pi. Then run:

```text
/zxe help
```

Run `/zxe` alone for command descriptions and a getting-started walkthrough; use `/zxe help new` for task creation details. Confirm the command is present and the `/zxe spec`, `/zxe plan`, `/zxe review-design`, `/zxe implement P-001`, and `/zxe review-code` aliases appear in help/autocomplete. The original `/human-led-*` prompts remain available. Pi advertises packaged skill metadata; the prompts request full methods only when needed. Loading the package does not authorize work or alter unrelated sessions without task selection.

## Standing project instructions

Optionally merge [AGENTS.md.template](templates/AGENTS.md.template) into the target project's existing guidance. Fill actual commands and boundaries, remove placeholders, and confirm which applicable instructions the agent read. Keep task IDs, paths, approval revisions, and execution state in task documents, not standing instructions. Do not install this manual policy into a Factory-run project, whose engine and worker assignments own transitions.

## Start a task

From a session in the project checkout:

```text
/zxe new fix-empty-csv --base main
```

Review and confirm the proposed worktree, branch, and base. Then follow the printed launch instructions: start a fresh Pi session in the new worktree, run `/zxe open fix-empty-csv`, and provide the original brief. The original session does not move directories. The command creates only a new branch/worktree and task templates; it does not approve design or authorize implementation.

If you prefer manual setup, create the worktree yourself and copy `templates/spec.md`, `plan.md`, and `progress.md` into `docs/tasks/<id>/` without overwriting existing work, then open that ID in Pi. Use the [workflow](README.md) for the human decisions and handoffs.

Factory hooks remain under `workflows/factory/scripts/`; manual sessions do not call them. Package helpers stay inside their owning skills. Project-specific verification instructions and helpers belong in the target project. Missing package resources are resolved by rebuilding the source package, not installing Factory dependencies.
