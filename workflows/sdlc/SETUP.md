# Setup

Requires macOS, Node.js 22.19+, Git, and an installed/authenticated Pi coding agent. This package was validated with Pi 1.0.3. It does not install a provider, select a model, or change credentials. Use your usual Pi setup first.

## Install once

From this repository's `workflows/sdlc/` directory:

```sh
npm run check
pi install "$PWD"
pi list
```

No `npm install`, build step, separate skill installation, Factory service, or Fabric service is required for the core package. Persistent subagents have the additional setup below. Pi supplies the extension APIs. Restart Pi after installation, or use `/reload` in an existing session. Launch plain `pi` from a project and enter `/sdlc`, `/sdlc skills`, and `/sdlc agents` to inspect the setup. Direct `/architect`, `/impact`, `/explain`, and `/rationale` commands are also available; enter one without arguments for help. Command conflicts are reported at startup and in `/sdlc help`.

`pi install` adds this package to personal Pi settings, so it is available in new worktrees without passing a flag. The extension registers commands/tools; the Pi package manifest exposes the skills. Neither performs downloads at startup.

## Switch from zxe

If the old package is installed, use `pi list` and remove its **exact listed source**, then install SDLC. A previous `workflows/human-led/pi` installation points at the old location after the rename. The paused package now lives at `workflows/zxe/pi`; its internal package/session names remain stable. Avoid loading both packages together because they expose overlapping methods.

```sh
pi remove /absolute/previous/package/path
```

This is an operator action. Nothing in the package modifies Pi settings automatically.

## Move or share the package

Copy the whole `sdlc/` directory, including `vendor/`, then run `pi install /absolute/copied/sdlc`. There are no links or runtime imports into the parent repository. The separately fetched persistent backend is excluded from archives; run its setup step on the new machine. To produce an archive:

```sh
npm pack
```

Extract it where it will remain and install the extracted package directory. `npm pack` checks integrity; it does not fetch upstream sources or publish anything. If an installed directory moves, remove its old Pi source and install the new path.

## Project configuration

Keep existing project instructions. Optionally merge verified facts from [AGENTS.md.template](templates/AGENTS.md.template). Do not overwrite an existing AGENTS.md. Choose your own task document names; the [usage guide](README.md) gives explicit scoped prompts.

The worktree-status and CI helpers require Python 3.10+; CI diagnostics also requires an operator-configured GitHub CLI. Project verification needs the project's own runtime and checks. Upstream skill helpers may require additional tools; read the selected skill before running its scripts. Vendoring is not permission to install dependencies or execute every helper.

## Bounded subagents

The extension uses your active Pi model/thinking and existing authentication. `pi` must be available on PATH when not running through the usual Node CLI entrypoint. Set `SDLC_PI_BIN` to an absolute Pi executable if needed; it is a single executable path, not a shell command. Set limits in [config.json](config.json).

Children disable extension, skill, prompt-template, and theme discovery. The assigned role and package paths are supplied explicitly; named skill bodies are read directly when needed. Project instruction files still apply. Reviewer tools are file-inspection only. Writable workers require separate linked Git worktrees. See the [delegation guide](README.md#delegate-a-bounded-assignment).

To remove this setup, use `pi remove /absolute/path/to/sdlc`. Project files and worktrees remain yours to manage.

## Persistent subagent setup

Requires `tmux` and `pi` on PATH, plus the existing Pi credentials. Install tmux using your normal machine provisioning if absent; this package does not install system software. From this SDLC package directory:

```sh
npm run setup:subagents
npm run check:subagents
```

Reload Pi. `/subagent` should now appear, and the package adds its role-aware `subagent` executable to the **current Pi process's PATH**. No global symlink, extra `pi install`, or personal settings edit is needed. Do not separately install another copy of badlogic's extension alongside this adapter.

Setup fetches [badlogic/pi-subagent](https://github.com/badlogic/pi-subagent) into ignored `.dependencies/pi-subagent`, selects the internally reviewed revision, and checks the source hashes recorded in [dependencies.json](dependencies.json). It does not update automatically or replace an existing checkout. If integrity checking fails, inspect local changes before moving that checkout aside and running setup again.

At the reviewed revision, upstream supplies no license file or package license declaration. Its source is therefore fetched locally rather than included in our distributed archive. Installation requires network access once; subsequent use is local. Copying an SDLC archive to another machine requires running setup there. An archive's missing backend leaves core commands and bounded delegation available, with a setup reminder at startup.

Use the [persistent workflow examples](README.md#persistent-subagents-with-badlogic). From Pi, asking for a persistent reviewer is enough; SDLC's wrapper defaults to a file-only scout when no role is named. Workers require a separate linked worktree. To inspect the wrapper directly, its portable location is `skills/pi-delegation/scripts/subagent`; invoking it by absolute path avoids PATH ambiguity.

Source and extension loading were validated with Pi 1.0.3. Fixture sessions exercised lifecycle behavior without model API requests; real model execution still uses your configured provider and credentials.
