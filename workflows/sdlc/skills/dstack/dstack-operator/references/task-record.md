# Task record

For operator-driven execution, resolve one canonical task record before implementation. Reuse a record designated by the user or existing project convention; otherwise use `tasks/<task-id>/task.md` in the task worktree. Use an issue ID or short task slug. This indexes the overall operator-managed effort, not every implementation task. Read existing artifacts before creating a record to avoid duplicates. Advice-only requests do not create or update files unless requested.

Read the record on continuation and reconcile its workspace, current assignment, decisions, and evidence with actual Git state and user instructions. Treat stale or conflicting claims as unresolved. Recorded decisions need a source/date and their actual scope; never infer authorization from a status or template. Preserve secrets and unrelated private content outside the record.

The [template](../assets/task.md) contains identity/scope, workspace binding, artifact links, decisions, and continuation sections. The record is context, not a workflow engine or proof of completion. Keep detailed specs, plans, and verification output in their own artifacts and link to them. Use Addy's [context-engineering](../../../../vendor/addy-agent-skills/skills/context-engineering/SKILL.md) for the substantive handoff.

## Helper

The bundled helper requires Python 3.10+. Commands use absolute paths to the skill and target project. It does not run Git, infer approvals, or decide task status.

```sh
python3 /absolute/operator/scripts/task-record.py init \
  --file /absolute/project-export/tasks/ENG-123/task.md \
  --task-id ENG-123 --repository /absolute/project \
  --worktree /absolute/project-export --branch feature/export \
  --base origin/main --objective 'Add CSV export'
python3 /absolute/operator/scripts/task-record.py read \
  --file /absolute/project-export/tasks/ENG-123/task.md
```

After reading, write the replacement section content to a temporary UTF-8 file and update only that section:

```sh
python3 /absolute/operator/scripts/task-record.py update \
  --file /absolute/project-export/tasks/ENG-123/task.md \
  --section continuation --content-file /absolute/continuation.txt \
  --expected-sha256 HASH_RETURNED_BY_READ
```

Sections are identity, workspace, artifacts, decisions, and continuation. Updates require the hash from the latest read/update, preserve other sections, and refuse stale writes. Initialization refuses existing records. Mutations use a lock; if a lock remains after interruption, verify no writer is active before removing it. Existing project records without these markers should be maintained in their existing format; do not replace them to satisfy the helper.

## Checkpoints and ownership

The operator maintains the record at setup, after a human decision, assignment completion, a blocker, and before returning control or handing off a session. Record the current assignment and stopping point, completed work, verification references/gaps, unresolved questions, and the next action. Do not rewrite it after every tool call. Complete initial pending fields before implementation; distinguish unknown information from an established fact.

The parent operator is the sole record writer during delegated work. Children return results separately. Direct engineering wrappers update the existing record when its path is supplied, but do not create duplicate task records; review-only assignments return suggested record updates to the operator rather than writing files. Close operator responses with the task-record path/link and the next action. If updating is blocked, report that fact and the missing continuation information explicitly.

Before removing the worktree, preserve the final record and required linked artifacts through authorized commits or an explicitly designated external location, then verify their presence there. Do not create a commit or remote write just to satisfy preservation without authorization. Retain the worktree when its record is unpreserved. Perform the final record update before the final preservation/commit so cleanup does not leave a newly dirty record behind. Branch-only preservation retains data but may still leave the next user needing a checkout; report where the record can be recovered.
