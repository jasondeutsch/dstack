# Human-Led AI Engineering

**Paused:** preserved as the zxe workflow. New upstream-based work is in [SDLC](../sdlc/README.md).

[Setup](SETUP.md) · [Pi package](pi/README.md) · [Templates](templates/) · [Interview workflow](../interview/README.md) · [Other scenarios](../../README.md)

You direct Pi, inspect the design, assign implementation tasks, evaluate evidence, and integrate changes. The package supplies context, skills, and workspace scaffolding. It has no stage machine, approval ledger, scheduler, or automatic task advancement. Factory/Fabric remain separate.

**Brief → spec and plan → independent design review → your approval → one task → feedback → code review → integration.**

## Workspace and task records

Follow [setup](SETUP.md) once to make the package available. Use one worktree per independent change and one active writer per worktree. Pause the author during review; shared ports, services, data, and browser profiles still need isolation. If B depends on A, wait for integration or explicitly base B on an A checkpoint and revalidate when A changes.

| Artifact under `docs/tasks/<id>/` | Responsibility |
| --- | --- |
| [spec.md](templates/spec.md) | Original intent, required behavior, constraints, task-specific evidence, and observable AC- criteria. |
| [plan.md](templates/plan.md) | Design, consequential decisions, P- tasks, dependencies, and intended verification. |
| [progress.md](templates/progress.md) | Recorded approvals, authorized task, human feedback, actual evidence, findings, and handoff. |

Keep one canonical file per purpose. Increment design revisions when content changes; record human approval of the exact pair in progress.md. Planned checks are not executed results. A checkpoint records claims to reconcile, not independent authority to continue.

For an overview, use `/zxe worktrees` or the root [status utility](../../scripts/README.md#inspect-worktrees). It shows Git state and recorded checkpoint fields without switching sessions or validating approvals. A small external task register can link each worktree to its documents and next action; avoid duplicating the full checkpoint.

## Create and select task context

From Pi in the target project:

```text
/zxe new fix-empty-csv --base main
```

Confirm the displayed ID, worktree path, branch, and base. The command creates `task/fix-empty-csv` and a sibling worktree containing `docs/tasks/fix-empty-csv/`. It never reuses an existing branch/path or transfers unfinished files from the source checkout. Start a fresh Pi session inside the printed worktree, then:

```text
/zxe open fix-empty-csv
```

Selection is session context only. It verifies paths and records task ID, worktree, and branch for resumption; it neither changes cwd nor assigns engineering work. Give Pi the original brief, objective, and known constraints. `/zxe status` displays current Git state and reread checkpoint claims.

## Specify and plan

Use the [spec prompt](pi/prompts/zxe spec.md):

```text
/zxe spec
```

It requests the shared specification method, repository investigation, relevant task-type evidence, and Markdown output. Inspect the scope, examples, ACs, assumptions, and unresolved questions yourself. Confirm consequential behavior before requesting the [plan prompt](pi/prompts/zxe plan.md):

```text
/zxe plan
```

Check the recommended approach, affected interfaces, dependencies, task boundaries, and verification. Each P-task should deliver a coherent outcome with AC coverage and an observable check; avoid a task for every edit. Keep meaningful alternatives/rationale in the plan unless project rules require ADRs. Small changes need short documents.

Prompt shortcuts request methods; they are not workflow stages. You can supply your own assignment instead. The package makes skills available together and overrides their HTML presentation defaults only for the selected human-led task. It does not choose models or change tool permissions.

## Review and approve the design

Pause the author and start a fresh Pi reviewer in the same worktree. If reading-only tools are sufficient:

```sh
pi --name fix-empty-csv-design-review --tools read,grep,find,ls
```

The installed package loads automatically. Keep needed extensions; `--no-extensions` would also suppress discovered package commands. Open the same task, provide the original brief independently of the author's summary, and invoke:

```text
/zxe open fix-empty-csv
/zxe review-design
```

The [review prompt](pi/prompts/zxe review-design.md) checks requirements, feasibility, interface/dependency consistency, and AC-to-task-to-verification coverage without editing. You evaluate F-findings, return accepted corrections to the author, and recheck actual revisions. A clean review is valid; stop repeating reviews when no new evidence or consequential question remains.

Approve the applicable document pair explicitly in the author session, for example:

```text
I approve spec revision 1 and plan revision 1. Record that decision in progress.md.
Do not begin implementation yet.
```

An extension command, reviewer recommendation, or checked task list is not your approval. Read-only investigations can conclude with supported findings and human acceptance without implementation or merging.

## Assign one implementation task

Continue with the author or start a new Pi session in this worktree, open the task, and supply the approved revisions and current assignment. Use the [implementation prompt](pi/prompts/zxe implement.md):

```text
/zxe implement P-001
```

This assigns that P-ID only under the explicit approved design. It requests prerequisite checks, current source inspection, scoped implementation, self-review, actual verification, and a progress update, then stops for your feedback. Inspect the diff and evidence. Correct the same task or explicitly authorize the next one:

```text
P-001 is accepted. Implement P-002 only under the same worktree and approved-design constraints.
Report actual results, update progress.md, and stop for my feedback.
```

If design changes, revise/review it and approve the new pair before accepting the changed scope. Do not rewrite requirements to excuse implementation. The prompts do not enforce filesystem boundaries or prove that every edit belongs to a P-ID; use appropriate permissions/isolation when needed.

## Use supporting capabilities

The package includes the shared methods; no individual skill-path configuration is needed.

| Need | Method |
| --- | --- |
| Establish or run application-level verification | [project-verification](../../skills/project-verification/SKILL.md). Use existing project procedures first; new harness authoring needs assignment scope. |
| Diagnose failed/unclear GitHub checks | [ci-diagnostics](../../skills/ci-diagnostics/SKILL.md). Diagnose before an unassigned repair; pending/unknown is not success. |
| Assess performance claims | [performance-measurement](../../skills/performance-measurement/SKILL.md). Declare comparable workload, source states, correctness, repeated measurements, and limitations. |
| Diagnose failures or review indirect effects | Existing [debugging](../../skills/evidence-based-debugging/SKILL.md) and [review](../../skills/critical-code-review/SKILL.md) methods. |

Read relevant language/design skills when the task needs them. Project-specific verification skills and helpers stay in the target project. Missing tools/access are reported limitations, not permission to install or mutate shared services.

## Review implementation

Pause the author; start a fresh Pi reviewer in the task worktree. Permit Bash only when verification needs it, then open the task and use the [code-review prompt](pi/prompts/zxe review-code.md):

```sh
pi --name fix-empty-csv-code-review --tools read,bash,grep,find,ls
```

```text
/zxe open fix-empty-csv
/zxe review-code
```

Review the complete task change against its actual baseline, including new/uncommitted files, callers, contracts, failure paths, AC coverage, and the assertions supporting completion. Report concrete F-findings and evidence; distinguish hypotheses and preferences from demonstrated defects. Bash can write; this assignment is not a sandbox.

Return confirmed findings to the implementation owner. Require correction with evidence, counterevidence, or an explicit blocker. Recheck affected behavior and unresolved ACs. You decide ready to integrate, needs changes, or blocked.

## Checkpoint and resume

When idle with no queued work:

```text
/zxe checkpoint
```

This asks Pi to reconcile current documents/source and update only progress.md with decisions already supplied, actual evidence, unresolved findings, and next action. It does not run new verification, approve anything, or advance tasks. Keep a compact handoff with links to larger evidence.

Use `pi --resume` to select the recorded session. Pi resumes in its stored cwd, which can differ from your terminal. The package restores only task selection and rechecks paths/branch. Read the checkpoint and actual files before editing. A fresh session needs the original brief, task selection, explicit current authorization, and applicable design approval. The footer/status and conversation history supplement this record.

## Commit and integrate

After acceptance, authorize a commit of reviewed source and agreed task documents, inspect included files, then stop the author's writes. Follow project PR requirements. For a local merge from a clean target checkout:

```sh
cd ../project
git switch main
git merge --no-ff --no-commit task/fix-empty-csv
```

Resolve conflicts against intended behavior. Verify the pending merge in this target checkout, accounting for changes now on main; task-worktree evidence does not verify the combined state. Assign that verification explicitly and require actual results. Resolve failures before committing, or use `git merge --abort`.

After accepting the combined result:

```sh
git commit -m "Merge task/fix-empty-csv"
git worktree remove ../project-fix-empty-csv
git branch -d task/fix-empty-csv
```

Adjust paths/branch names to the task. Stop task-owned processes and preserve needed evidence before cleanup; skip the merge commit if already merged. Record where work landed and agreed follow-up. None of these actions is automatic in the package.
