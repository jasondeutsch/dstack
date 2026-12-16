---
name: worktree-status
description: Inspect a selected repository's registered Git worktrees and recorded Dstack task records, reconcile branch and workspace mismatches, and summarize which tasks need attention. Use for multi-worktree task overviews or orienting before a handoff.
---

# Inspect worktree task state

Use the bundled read-only helper for the repository named by the user or assignment:

```sh
python /path/to/worktree-status/scripts/worktree-status.py \
  --repo /absolute/project --json
```

Requires Python 3.10+ and Git. The helper enumerates only that repository's registered worktrees, reads Git status without optional index locks, and extracts marked identity, workspace, and continuation fields from `.tasks/<task-id>/task.md`. It reports committed HEAD, branch/detached state, staged/unstaged/untracked/conflict counts, locks, unavailable paths, and recorded task ID, workspace/branch/base, assignment, blockers, and next action. It never creates, repairs, switches, prunes, deletes, or commits worktrees.

Keep observation and recorded claims distinct. `binding: matches` means the checkpoint's absolute worktree field matches that path, not that its approval or evidence was validated. `other-worktree` records may be history inherited from the base branch. Do not select a current task merely because its document is newest or its P-ID looks ready. Report ambiguous or unbound checkpoints and branch mismatches. A recorded assignment does not prove an agent is active.

Summarize the worktree/branch, local change counts, matching task records, recorded assignment/blockers/next action, and material discrepancies. If the user wants to resume a task, read its actual task record, spec, and plan, check current source/evidence, and reconcile with the explicit current assignment before editing. Do not infer permission to continue from a checkpoint or this report.

The helper only inventories the default Dstack record location and recognizes the [canonical marker format](../dstack/dstack-operator/assets/task.md). It does not parse project-specific or externally assigned records, infer approval from decision text, or inspect process/port ownership or session transcripts. Inspect designated records directly when needed. Return a partial view honestly when a worktree cannot be inspected. Diagnostics are not defects in application code.

Exit 0 means a complete snapshot, which may include warnings. Exit 2 means partial or unavailable data. No file is changed and no evidence is upgraded to approval by running this skill.
