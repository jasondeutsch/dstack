# Repository utilities

These root entry points are for operators and CI. The Python scripts use the standard library and require Python 3.10 or newer. The repository and worktree checks also require Git.

| Entry point | Purpose |
| --- | --- |
| [check-repo.py](check-repo.py) | Structural checks of documentation, skill metadata, references, and symlinks. |
| [worktree-status.py](worktree-status.py) | Read-only overview of a selected repository's Git worktrees and recorded task checkpoints. |
| [setup-pi.py](setup-pi.py) | Preview or add dstack settings to a personal or project Pi installation. |

Agents use the [worktree-status skill](../skills/worktree-status/SKILL.md) and its bundled helper. The root status entry point delegates to that same implementation; there is no second copy. Other agent-invoked helpers stay inside their owning skill.

## Check this repository

From the dstack root:

```sh
python scripts/check-repo.py
python scripts/check-repo.py --json
```

The default root is the checkout containing this script. Use `--repo /absolute/checkout` to check another explicitly selected Git worktree root.

The checker enumerates tracked and untracked files through Git, respecting ignore rules and skipping deleted files. It checks:

- Existing targets for local inline/image Markdown links and reference definitions, including URL-encoded paths. Anchors and query strings do not change the file target.
- Broken symlinks, without traversing linked directories or inspecting external dependencies.
- SKILL.md frontmatter boundaries, required name/description strings, duplicate top-level fields, name syntax/directory agreement, and length limits.
- Literal skill-relative `scripts/<file>.py`, `.mjs`, `.js`, and `.sh` references, including those in command examples. Illustrative absolute paths are not resolved.

It ignores fenced code when checking Markdown links. It does not fetch remote URLs, validate heading anchors or the complete YAML/Markdown schemas, execute referenced scripts, or establish behavioral correctness. Folded/multiline descriptions are supported for the required-field checks; this is not a replacement for a harness-specific skill validator.

Exit 0 means the structural checks passed, 1 means findings, and 2 means the repository could not be checked. Text output lists findings; `--json` emits counts and structured errors. No fixes are applied.

## Inspect worktrees

```sh
python scripts/worktree-status.py --repo /absolute/project
python scripts/worktree-status.py --repo /absolute/project --json
```

`--repo` defaults to your current directory, not the dstack checkout. It may be any directory in the selected Git repository. Only its registered worktrees are inspected. Git status runs without optional index locks; staged, unstaged, untracked, and conflict counts are separate and can overlap for a path with both staged and unstaged changes.

For each available worktree, the helper reads `docs/tasks/*/progress.md` using the legacy `Current checkpoint` section (Worktree, Branch / base, Approved design, Authorized task, Stage / active session, and Next action fields). It reports recorded workspace/branch, approved revisions, authorized P-ID, stage/session, and next action. It does not parse SDLC `.tasks/<id>/task.md` records, free-form external task registers, or interview task.md files.

Checkpoint binding is explicit:

- `matches`: recorded absolute worktree equals the observed path. Branch mismatches are warnings.
- `other-worktree`: record points elsewhere; it may be history inherited from the base branch.
- `unbound` / `invalid`: workspace was not filled in, or was not absolute.

Multiple matching records are ambiguous. Missing/malformed/unreadable checkpoints and unavailable worktrees are reported; external checkpoint symlinks are not read. A session name is recorded information, not proof that a process is running. The helper does not inspect live ports/processes or workflow-engine state.

Exit 0 means the snapshot completed, even if it includes warnings; exit 2 means some requested data was unavailable. A matching checkpoint or clean Git state never grants task authorization. Reconcile the original assignment, current documents, and actual files before resuming. Neither utility creates, switches, prunes, removes, commits, or repairs anything.

## Package maintenance

`npm run check` verifies vendored checksums, skill metadata, duplicate names, and configured command targets. `npm pack` runs the same checks. These commands perform no installation, model calls, or remote requests.

Subagent execution is supplied by the separately installed `pi-subagents` Pi package. Install it using the native package manager as documented in [setup](../docs/setup.md#subagent-setup). This directory provides no subagent loader, CLI shim, or backend installer. Agent-called helpers remain bundled with their owning skills.

`python3 scripts/sync-upstream-commands.py --check` verifies generated command prompts against the vendored TOML (Python 3.11+ for maintainers). Without --check it regenerates commands.json and its checksum after reviewed upstream updates. It never fetches sources or changes prompt content.
