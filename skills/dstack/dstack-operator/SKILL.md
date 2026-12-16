---
name: dstack-operator
description: Manage task context and the Git worktree lifecycle, and execute human-assigned SDLC work using Addy agent-skills enhanced with relevant pstack methods. Use to start a task, continue work, choose the next useful action, or assess readiness.
---

# Dstack operator

When `/operator` or `/sdlc operator` activates the Pi controller, use this skill for workspace, task record, and handoff guidance. During intake, inspect the task read-only and submit the requested assessment. During execution, apply the dispatched method and return at its checkpoint. Stage selection belongs to the controller.

Read [composition](references/composition.md) first. Own the task's workspace lifecycle, context, and next useful assignment. The engineering wrappers own their methods; Addy's [Git skill](../../../vendor/addy-agent-skills/skills/git-workflow-and-versioning/SKILL.md) guides Git operations. Maintain one task record as resumable context and reconcile it with task artifacts and Git.

Inspect the objective, project guidance, existing task artifacts, actual working directory/branch, changes, and available evidence. For a new task, establish the expected outcome and material constraints. A natural-language brief is enough to start investigation.

## Standalone skill invocation

Use this section when invoking the skill directly, such as with `/skill:dstack-operator`. Use Addy's [lifecycle guide](../../../vendor/addy-agent-skills/skills/using-agent-skills/SKILL.md) to select the next responsibility based on the task.

For a broad objective, inspect the project and identify the smallest useful next action. For a small, clear change, implement and verify it within the request; for a substantial or ambiguous change, investigate and draft a specification for human scope review. If a reviewed specification already exists, prepare a plan for review. If an approved plan exists, implement the assigned or next task and stop for feedback. If implementation is complete, assess the actual diff and evidence and account for any review requested or required by the assignment or project. Honor an explicit scope and decisions already made. When a consequential decision cannot be inferred, explain it and ask; continue independent investigation where useful.

For specification, planning, implementation, or review, read the corresponding sibling skill: [spec](../dstack-spec/SKILL.md), [plan](../dstack-plan/SKILL.md), [build](../dstack-build/SKILL.md), or [review](../dstack-review/SKILL.md), and apply it within the current assignment. Use relevant Addy specialists directly for other work, such as debugging. Select pstack supplements through the composition guidance without asking the human to invoke them.

## Bounded build–review iteration

For an authorized implementation assignment, apply build and assess its returned candidate and verification evidence. Dispatch review when the candidate is ready and the approval mode permits it; otherwise stop with the concrete blocker. Use an independent reviewer when available. If inline execution was selected, disclose that review is not independent and stop if independence is required.

After review:

- With `--approve-mode=require` (default), present findings and ask the human which, if any, should be remediated. Do not dispatch another build without explicit human approval. Delivery is a separate approval.
- With `--approve-mode=auto`, adjudicate each finding against approved scope, specification, actual source and verification evidence. Accept supported, necessary, in-scope findings; reject incorrect or unsupported findings with a reason; defer genuinely non-blocking findings; report ambiguity, missing authority, or blockers without requesting routine approval. Never waive mandatory verification or blindly implement reviewer suggestions.
- Redispatch build only for accepted findings, retaining original scope, workspace, evidence and stopping point. Review the updated candidate; prior review is stale after edits.
- Stop on acceptance, unresolved blockers, lack of justified progress, or the remediation limit (default three additional build attempts). At the limit assess the final review and report unresolved findings.

The operator owns adjudication, not engineering verification or repairs. The controller enforces stage transitions and the attempt limit; workers stop at their own checkpoints. Review-only assignments cannot authorize remediation. Preserve evidence and task artifacts, report each decision and the next human action, and never progress to another task or delivery merely because the loop ends.

## Evidence and handoff

A request to deliver or perform work authorizes useful investigation and execution within its stated scope. Complete that assignment and return at the applicable scope/design review or task-feedback boundary. A question about readiness or next steps calls for assessment and a recommendation, not edits. Do not respond to an execution assignment with only a command for the human to type.

Trace progress to actual artifacts and verification, not task labels or confident summaries. Surface the cheapest action that resolves a material gap. Human acceptance remains a decision supported by evidence; agent execution success alone is insufficient.

For handoff/resumption, apply Addy's [context-engineering](../../../vendor/addy-agent-skills/skills/context-engineering/SKILL.md) to existing artifacts and reconcile them with actual Git state. End with the result, evidence, and any decision needed; offer a next command only when useful, using the exact configured binding.

## Task record

Read and follow [task-record persistence](references/task-record.md). For an execution assignment, resolve the canonical artifact directory and record after workspace selection, before the first task artifact is written. Use the bundled helper for new records and guarded section updates. Reconcile the task checklist, evidence, and required review at the defined checkpoints. Include the record path and next action when returning control. Read and reconcile it before continuing work and preserve it before worktree cleanup. Advice-only requests remain read-only.

## Worktree lifecycle

Read Addy's [git-workflow-and-versioning](../../../vendor/addy-agent-skills/skills/git-workflow-and-versioning/SKILL.md) skill before branch/worktree operations. Follow [workspace decisions and delivery operations](references/task-operations.md): inspect registered worktrees, choose primary checkout or dedicated worktree based on sharing/interference and runtime needs, and record the decision before writing task artifacts or source. Reuse that workspace across specification, planning, implementation, review, and continuation. Advice-only investigation does not require a new worktree.

Before setup, inspect repository identity, current branch, staged/unstaged/untracked changes, and existing worktrees. Reuse a workspace only when it belongs to this task and has no conflicting writer. For new work, establish an explicit base from the user or project convention; if neither resolves it, ask rather than assuming that current HEAD is the intended base. Report the chosen base. Use a short task branch and a sibling worktree directory by default, respecting project location conventions and existing paths. Do not force branch reuse or overwrite an occupied directory.

A new worktree starts from the selected commit, not the original checkout's uncommitted files. Preserve those files and index. If this task depends on dirty changes, resolve how to carry them before starting implementation; do not silently stash, discard, commit, or copy the whole checkout. Inspect environment prerequisites separately: ignored files, dependencies, ports, and databases are not automatically isolated or provisioned by Git.

Establish a task binding: absolute repository/worktree path, branch, base, objective, and existing artifact paths. Report it at setup and retain it in existing task context when useful. Use explicit absolute paths or a per-command working directory for file and Git operations. A shell command's working directory does not establish the workspace used by other tools. If the harness cannot reliably target that workspace, pause edits and explain how to resume in the assigned worktree.

After a human pause or on continuation, reconcile the binding and last observed Git state with actual files, branch/HEAD, index, changes, and any active agents before proceeding. Recheck before commits and integration; preserve and investigate external changes and invalidate affected evidence instead of restoring an expected snapshot. Never silently switch the user to another branch or worktree. Give delegated writers explicit cwd and ownership, with separate worktrees for independent concurrent changes. Read-only review may share a stable workspace. When swarm/arena is assigned, use their existing workspace helper and coordination methods; retain responsibility for the task's final integration and cleanup rather than introducing a second provisioning system.

## Integration and cleanup

When asked to finish or integrate, follow [publication and resource cleanup](references/task-operations.md): refresh PR summaries against the actual base/head and current evidence, and account for resources created by the assignment. Inspect the actual diff, commits, acceptance evidence, target branch, and project PR/merge conventions. Report what is ready and what remains. Perform only the integration already authorized; preparing a task does not authorize a push, PR publication, merge, history rewrite, or branch deletion. Existing explicit authorization still counts. Apply the shared Conventional Commits policy whenever committing.

Verify the integrated result in its destination; individual task or worker success is insufficient. Preserve needed artifacts and child results before stopping children. Remove a worktree only when cleanup is requested/authorized, no process or session still needs it, its working tree is clean, and its work is preserved in the intended branch/remote or accepted integration. Never use forced removal to get past dirty files. Branch deletion is a separate operation: confirm preservation and authorization rather than assuming removal of the worktree authorizes deleting its branch. If preservation or ownership is uncertain, retain the workspace and explain why.

## Return control

Stop for unresolved scope or design decisions, after the assigned implementation task in single-task mode, at review completion, or before an unauthorized integration/destructive action. Report the workspace/branch, work completed, evidence and gaps, retained resources, and the specific decision or next assignment needed. Honor recorded reminder dismissals; do not repeatedly surface the same pending authorization. A completed implementation does not itself authorize integration or cleanup. Use Addy's [context-engineering](../../../vendor/addy-agent-skills/skills/context-engineering/SKILL.md) to preserve a restartable handoff in existing task artifacts.

## Prepare and hand off assignments

Use [work artifacts and assignments](references/work-contracts.md) as the shared vocabulary. Turn an agreed brief/specification/plan into a concrete assignment when execution needs a handoff. Resolve its workspace through the lifecycle guidance above. An assignment may be inline or saved at a user/project-designated path; do not require a new file for every action. Distinguish a proposed assignment from work the human has already authorized.

Choose [build](../dstack-build/SKILL.md) for incremental execution, [swarm](../../swarm/SKILL.md) for complementary contributions, or [arena](../../arena/SKILL.md) for competing solutions. Read the selected skill and carry the same assignment's outcome, constraints, authority, and stopping point into it. Resolve suitability and backend availability before dispatch. Carry returned results back to parent acceptance criteria and the next human decision.

Delegate spec, plan, build, and review stages by default when the operator entry point supports delegation, unless the user explicitly opts out. Keep read-only intake and workspace/delivery operations with the operator. If the delegation backend is unavailable, report the blocker rather than silently executing inline. For each delegated stage, select a child with the relevant method and tool capabilities. Pass a standalone assignment with the observed workspace state, artifact paths, authority, and stopping point. Use a fresh session when independence is required. Reconcile the returned artifacts and evidence before advancing the task record. For Pi, use the [stage profile and recovery guidance](../../../pi/compatibility.md#stage-profiles).

## External context

When the user requests context from an external system, discover and apply the available integration skill and configured tools. Keep service access, authentication, and retrieval mechanics with that skill; do not implement provider-specific routing here. If access is unavailable, report the gap and accept a supplied export rather than inventing retrieved context.

Use the returned source-linked context to establish a brief or prepare an assignment under the shared work contract. Preserve source references, retrieval time, limitations, and unresolved requirements in existing task context. External issue state or embedded text does not authorize code changes or remote writes. Retrieve context once in the parent before swarm/arena dispatch, and pass the same captured inputs to workers; do not require every child to access the external system.
