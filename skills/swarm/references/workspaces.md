# Shared workspace helper

Swarm owns `scripts/workset.py`; arena uses the same bundled helper. Both skills ship together in the SDLC package. Requires Python 3.10+ and Git. It provisions workspaces and captures provenance, not agents or workflow state.

## Prepare

Use a new run directory outside the source worktree. Member names are lowercase letters/digits/hyphens and start with a letter. Include an integration member if the parent needs a clean synthesis workspace.

```sh
python /absolute/dstack/skills/swarm/scripts/workset.py prepare \
  --repo /absolute/project --run-dir /absolute/project-swarm \
  --kind swarm --members parser endpoint integration
```

Every member starts at the same resolved commit, with its own branch and working tree. The output and `workset.json` record absolute paths, branch names, baseline, and report destinations. Source branches, HEAD, working files, and the real source index stay unchanged. Existing run directories and branches are never adopted or replaced; partial failures preserve an inspection record and any created worktrees.

A dirty source requires an explicit choice:

- `--snapshot`: include current working-file content and non-ignored new files using a private Git index and snapshot commit object. No commit is added to the source branch; staging distinctions are not reproduced. Use this when the assignment includes uncommitted changes.
- `--committed-only`: explicitly exclude local source changes and use the named commit. `--base REF` selects a different committed baseline; snapshot requires the current HEAD.

Ignored files, dependency installations, submodule working-file changes, and external services are not provisioned or copied. A worktree isolates Git files, not databases, ports, caches, or all filesystem access. Arrange those resources as required by the project.

## Collect

After workers finish writing:

```sh
python /absolute/dstack/skills/swarm/scripts/workset.py status --run-dir /absolute/project-swarm
python /absolute/dstack/skills/swarm/scripts/workset.py collect --run-dir /absolute/project-swarm
```

Collect creates a new collection directory with `collection.json`, binary-capable patches, and copies of assigned reports that exist. Patches compare each complete working-file tree against the common baseline, covering committed changes, staged/unstaged tracked changes, deletions, and non-ignored new files. This uses private indexes and Git objects; it does not stage or edit participants' working files. Earlier collections are retained. Collect only after writers are idle; it does not lock them.

Each entry records HEAD, current branch/status, captured tree, changed paths, patch SHA-256, and report locations. Missing reports remain visible; their absence is not a pass. Exit 2 means setup failure or incomplete inspection/collection; inspect the errors. Source capture does not establish correctness or verify report claims. Inspect the captured patch/tree when judging; do not assume a subsequently edited worktree still matches it.

## Integrate

The parent chooses the patches and order. For example, inside a designated integration worktree at the recorded baseline:

```sh
git apply --check --index /absolute/run/collections/COLLECTION/parser.patch
git apply --index /absolute/run/collections/COLLECTION/parser.patch
```

Apply other complementary slices only after checking them against the current integrated state. For arena, start with the selected candidate, then make specific justified improvements from alternatives. Do not apply every competing patch. Git apply stages the selected changes; it does not commit. Re-run acceptance/regression checks on the combined result. Preserve candidate workspaces and reports while resolving conflicts.

Worktree cleanup is a separate operator decision. This helper never removes worktrees, resets files, deletes branches, merges, pushes, or invokes a model.
