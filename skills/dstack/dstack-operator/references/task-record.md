# Task record

For operator-driven execution, resolve one canonical artifact directory and task record before the first task artifact is written. Reuse a record designated by the user or existing project convention; otherwise use `.tasks/<task-id>/task.md` in the task worktree. Use an issue ID or short task slug. This indexes the overall operator-managed effort, not every implementation task. Read existing artifacts before creating a record to avoid duplicates. Advice-only requests do not create or update files unless requested.

Read the record on continuation and reconcile its workspace, current assignment, decisions, and evidence with actual Git state and user instructions. Treat stale or conflicting claims as unresolved. Recorded decisions need a source/date and their actual scope; never infer authorization from a status or template. Preserve secrets and unrelated private content outside the record.

The [template](../assets/task.md) contains identity/scope, workspace binding and observations, artifact links, decisions, continuation, reminder preferences, and owned-resource information within the existing five sections. The record is context, not a workflow engine or proof of completion. Keep detailed specs, plans, and verification output in their own artifacts and link to them. Use Addy's [context-engineering](../../../../vendor/addy-agent-skills/skills/context-engineering/SKILL.md) for the substantive handoff.

## Helper

The bundled helper requires Python 3.10+. Commands use absolute paths to the skill and target project. It does not run Git, infer approvals, or decide task status.

```sh
python3 /absolute/operator/scripts/task-record.py init \
  --file /absolute/project-export/.tasks/ENG-123/task.md \
  --task-id ENG-123 --repository /absolute/project \
  --worktree /absolute/project-export --branch feature/export \
  --base origin/main --objective 'Add CSV export'
python3 /absolute/operator/scripts/task-record.py read \
  --file /absolute/project-export/.tasks/ENG-123/task.md
```

After reading, write the replacement section content to a temporary UTF-8 file and update only that section:

```sh
python3 /absolute/operator/scripts/task-record.py update \
  --file /absolute/project-export/.tasks/ENG-123/task.md \
  --section continuation --content-file /absolute/continuation.txt \
  --expected-sha256 HASH_RETURNED_BY_READ
```

Sections are identity, workspace, artifacts, decisions, and continuation. Updates require the hash from the latest read/update, preserve other sections, and refuse stale writes. Initialization refuses existing records. Mutations use a lock; if a lock remains after interruption, verify no writer is active before removing it. Existing project records without these markers should be maintained in their existing format; do not replace them to satisfy the helper.

## Checkpoints and ownership

The operator maintains the record at setup, after a human decision, assignment completion, a blocker, and before returning control or handing off a session. Record the current assignment and stopping point, completed work, verification references/gaps, unresolved questions, and the next action. Do not rewrite it after every tool call. Complete initial pending fields before implementation; distinguish unknown information from an established fact.

At execution checkpoints, reconcile completion against the actual diff or artifacts and the assignment's acceptance evidence. When an existing task checklist is in scope, update the relevant entries using verified results, including for work delivered without a commit. Leave entries with missing evidence open and record the gap. Link the checklist and evidence from the existing task record. Record the source and status of any required independent review in the continuation section, with the reviewed candidate and report path when available. Track implementation completion and publication readiness separately.

The parent operator is the sole record writer during parallel delegated work. In controller-owned single-stage delegation, the operator may assign its sole spec, plan, or build worker to maintain the record for that stage while the parent does not write concurrently. The parent retains routing, acceptance, and reconciliation responsibility. Children return results separately. Direct engineering wrappers update the existing record when its path is supplied, but do not create duplicate task records; review-only assignments return suggested record updates to the operator rather than writing files. Close operator responses with the task-record path/link and the next action. If updating is blocked, report that fact and the missing continuation information explicitly.

Before removing the worktree, preserve the final record and required linked artifacts through authorized commits or an explicitly designated external location, then verify their presence there. Do not create a commit or remote write just to satisfy preservation without authorization. Retain the worktree when its record is unpreserved. Perform the final record update before the final preservation/commit so cleanup does not leave a newly dirty record behind. Branch-only preservation retains data but may still leave the next user needing a checkout; report where the record can be recovered.

## Artifact location and retention

The default canonical directory is `.tasks/<task-id>/`, with `task.md` as its index. Resolve its absolute path and authority before the first draft. Existing explicitly assigned locations and established project conventions take precedence; do not move a live `tasks/` tree or fork its contents merely to adopt this default. Use the issue ID or a short slug, not necessarily the branch name.

Place new task specifications, plans, assignments, and saved results in that directory unless another canonical location is designated. Create only artifacts needed for the assignment. Keep transient scratch outside the source tree. Machine-local source materials are provenance inputs; preserve the relevant requirements/decisions in accessible canonical artifacts before relying on them for review or handoff. Do not silently rewrite project guidance to change source authority when it conflicts; surface and resolve it.

A dot directory is not automatically ignored. Follow the project's tracking/privacy policy and the user's publication scope: retain reviewable decision/specification artifacts through normal version control or a designated durable location, and exclude credentials or bulky/transient runtime data. Do not automatically commit every task artifact or add a blanket ignore rule. Retain task history after integration according to project policy; no automatic archive/delete schedule or mandatory directory README is imposed. Artifacts remain editable through normal review after push.

Record the toolkit revision (and local modification status when known) or packaged version with source references when establishing the record, so later feedback identifies the instructions actually used. Record the workspace decision, sharing, runtime bindings, and observed Git state using [task operations](task-operations.md). Track reminder dismissals separately from pending work, and list owned temporary resources with cleanup/retention conditions. Maintain existing records in place and add these fields at the next meaningful checkpoint; do not replace or reinitialize them.
