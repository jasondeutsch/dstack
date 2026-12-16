# Task record

For operator-driven execution, resolve one canonical artifact directory and task record before the first task artifact is written. Reuse a record designated by the user or existing project convention; otherwise use `.tasks/<task-id>/task.md` in the task worktree. For a new default record, allocate the ID with the helper’s `init --slug` before writing other artifacts. Use a short feature slug and record the ticket separately when known. This indexes the overall operator-managed effort, not every implementation task. Read existing artifacts before creating a record to avoid duplicates. Advice-only requests do not create or update files unless requested.

Read the record on continuation and reconcile its workspace, current assignment, decisions, and evidence with actual Git state and user instructions. Treat stale or conflicting claims as unresolved. Recorded decisions need a source/date and their actual scope; never infer authorization from a status or template. Preserve secrets and unrelated private content outside the record.

The [template](../assets/task.md) is the task manifest and uses five sections:

- **Identity:** stable task ID, creation time, optional ticket, objective, and sources.
- **Workspace:** repository, worktree, branch, comparison base, resolved commit, and observed Git state.
- **Artifacts:** links to the specification, plan, checklist, assignments, and results.
- **Decisions:** dated history with source, scope, artifact revision where relevant, and any decision superseded. Keep mutable approval status out of specifications and plans.
- **Continuation:** current stage and assignment, last completed checkpoint, candidate, verification and review links, implementation and publication status, blockers, and the next action. Record reminder preferences and owned resources here as well.

Keep detailed specs, plans, and verification output in their own artifacts and link to them. Use Addy's [context-engineering](../../../../vendor/addy-agent-skills/skills/context-engineering/SKILL.md) for the substantive handoff.

## Helper

The bundled helper requires Python 3.10+. Commands use absolute paths to the skill and target project. It does not run Git, infer approvals, or decide task status.

```sh
python3 /absolute/operator/scripts/task-record.py init \
  --slug csv-export --ticket ENG-123 --repository /absolute/project \
  --worktree /absolute/project-export --branch feature/export \
  --base origin/main --objective 'Add CSV export'
python3 /absolute/operator/scripts/task-record.py read \
  --file /absolute/project-export/.tasks/20261216T214343.079Z-0000--csv-export/task.md
```

Use the ID and path printed by `init`. An ID contains a UTC timestamp to millisecond precision, a four-digit sequence, and the feature slug. IDs sort by allocation order within the worktree even for simultaneous creations or a backward clock adjustment. `Created (UTC)` records the actual wall-clock creation time. Ordering across worktrees depends on their clocks. Keep the ID stable across scope and ticket changes. Existing IDs and explicit record paths remain valid for continuation. Use `init --file <path> --task-id <id>` when a project prescribes the record's path and ID.

After reading, write the replacement section content to a temporary UTF-8 file and update only that section:

```sh
python3 /absolute/operator/scripts/task-record.py update \
  --file /absolute/project-export/.tasks/20261216T214343.079Z-0000--csv-export/task.md \
  --section continuation --content-file /absolute/continuation.txt \
  --expected-sha256 HASH_RETURNED_BY_READ
```

Append a decision using the hash from the latest read or write:

```sh
python3 /absolute/operator/scripts/task-record.py append-decision \
  --file /absolute/project-export/.tasks/20261216T214343.079Z-0000--csv-export/task.md \
  --expected-sha256 HASH_RETURNED_BY_READ \
  --decision 'Approved implementation of P-002' \
  --source 'User approval in the task thread' --scope 'P-002 only' \
  --artifact 'plan.md at reviewed revision' --supersedes D-001
```

Supply `--supersedes` only when replacing a recorded decision. Keep the prior entry as history. Updates verify the latest content hash and preserve other sections. Initialization refuses existing records. If an allocation or write lock remains after interruption, verify no writer is active before removing it. Maintain existing project records without markers in their existing format.

## Checkpoints and ownership

The operator maintains the record at setup, after a human decision, assignment completion, a blocker, and before returning control or handing off a session. Record the current assignment and stopping point, completed work, verification references/gaps, unresolved questions, and the next action. Do not rewrite it after every tool call. Complete initial pending fields before implementation; distinguish unknown information from an established fact.

At execution checkpoints, reconcile completion against the actual diff or artifacts and the assignment's acceptance evidence. Update the existing checklist from verified results and leave items with missing evidence open. Record the candidate commit SHA and, for a dirty candidate, its relevant working-state fingerprint or a reference to the captured diff and in-scope untracked files. Link verification and independent review evidence with its covered candidate and verdict. Reassess affected checks when the candidate changes. Record implementation and publication separately, including actual commit, push, or PR references when those operations occur. A recorded decision does not replace any required operator approval for the current invocation.

The parent operator is the sole record writer during parallel delegated work. In controller-owned single-stage delegation, the operator may assign its sole spec, plan, or build worker to maintain the record for that stage while the parent does not write concurrently. The parent retains routing, acceptance, and reconciliation responsibility. Children return results separately. Direct engineering wrappers update the existing record when its path is supplied, but do not create duplicate task records; review-only assignments return suggested record updates to the operator rather than writing files. Close operator responses with the task-record path/link and the next action. If updating is blocked, report that fact and the missing continuation information explicitly.

Before removing the worktree, preserve the final record and required linked artifacts through authorized commits or an explicitly designated external location, then verify their presence there. Do not create a commit or remote write just to satisfy preservation without authorization. Retain the worktree when its record is unpreserved. Perform the final record update before the final preservation/commit so cleanup does not leave a newly dirty record behind. Branch-only preservation retains data but may still leave the next user needing a checkout; report where the record can be recovered.

## Artifact location and retention

The default canonical directory is `.tasks/<task-id>/`, with `task.md` as its index. Resolve its absolute path and authority before the first draft. Existing explicitly assigned locations and established project conventions take precedence; do not move a live `tasks/` tree or fork its contents merely to adopt this default. Keep existing task directories in place.

Place new task specifications, plans, assignments, and saved results in that directory unless another canonical location is designated. Create only artifacts needed for the assignment. Keep transient scratch outside the source tree. Machine-local source materials are provenance inputs; preserve the relevant requirements/decisions in accessible canonical artifacts before relying on them for review or handoff. Do not silently rewrite project guidance to change source authority when it conflicts; surface and resolve it.

A dot directory is not automatically ignored. Follow the project's tracking/privacy policy and the user's publication scope: retain reviewable decision/specification artifacts through normal version control or a designated durable location, and exclude credentials or bulky/transient runtime data. Do not automatically commit every task artifact or add a blanket ignore rule. Retain task history after integration according to project policy; no automatic archive/delete schedule or mandatory directory README is imposed. Artifacts remain editable through normal review after push.

Record the toolkit revision (and local modification status when known) or packaged version with source references when establishing the record, so later feedback identifies the instructions actually used. Record the workspace decision, sharing, runtime bindings, and observed Git state using [task operations](task-operations.md). Track reminder dismissals separately from pending work, and list owned temporary resources with cleanup/retention conditions. Maintain existing records in place and add these fields at the next meaningful checkpoint; do not replace or reinitialize them.
