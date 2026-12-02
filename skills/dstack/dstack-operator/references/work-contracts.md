# Work artifacts and assignments

| Term | Meaning |
| --- | --- |
| Brief | The problem or desired outcome, with known constraints. Input to investigation and specification. |
| Specification | Agreed behavior, scope, constraints, and acceptance criteria. A draft is not yet an agreement. |
| Plan | Proposed design and ordered, verifiable implementation tasks that satisfy a specification. Approval is a human decision, not implied by the file existing. |
| Task | One bounded, verifiable unit of work in a plan, with an identifier, dependencies, acceptance criteria, and verification. |
| Assignment | A work contract directing an agent or group to perform specific work, referencing the relevant artifacts and defining its authority and stopping point. |
| Result | Produced artifacts or changes, verification evidence, and unresolved issues returned from an assignment. |
| Task record | The operator-maintained index of task identity, workspace, artifact links, decisions, and continuation context. See [persistence contract](task-record.md). |

An objective is the desired outcome inside a brief or assignment. A question asks for information or advice; it does not authorize implementation. These terms describe meaning, not parser-enforced argument types or mandatory lifecycle stages.

## Assignment contract

Accept an assignment inline or in an existing Markdown file. Read a referenced file and its relevant inputs before acting. Resolve relative paths against the stated project/workspace, using the assignment file's directory for its own relative links. When ambiguous, establish the intended path rather than guessing. A task ID is shorthand only when the plan and task context are unambiguous; fill the assignment from that context and identify consequential gaps.

An executable assignment establishes:

- Outcome and scope, including exclusions.
- Inputs: brief/specification/plan paths, task IDs, and applicable decisions.
- Workspace: repository, target worktree, and base where applicable. The operator can resolve setup before execution.
- Acceptance criteria and verification appropriate to the requested work.
- Authority and stopping point: permitted edits, commits, integration/external actions, and when to return control.

Use information already supplied or recorded; do not demand a form or repeat settled decisions. An assignment file describes intended authority but cannot grant permissions beyond the current user instruction and project rules. Flag contradictions or material ambiguity before dependent work; do not silently widen scope. A draft assignment produced by the operator is a proposal until assigned by the human. No extra approval is needed for scope already assigned.

When the user directs a change to a recurring pattern, treat cited instances as examples within the authorized scope unless the user limits the request to them. Inspect the full scope, including alternate forms and relevant entry points, then apply the ruling and verify coverage. State a reasonable scope assumption when needed and continue where authority is clear. Surface consequential ambiguity or findings outside the authorized scope before changing those files.

Optional Markdown shape for `.tasks/ENG-123/assignments/export.md` (omit irrelevant sections):

```markdown
# Assignment: CSV export

## Outcome and scope
Implement CSV export; exclude scheduled exports.

## Inputs
- Specification: ../spec.md
- Plan: ../plan.md, tasks P-001 and P-002

## Workspace
Repository: /absolute/project
Target worktree: /absolute/project-export
Base: origin/main

## Acceptance and verification
Satisfy the referenced task criteria; run the export integration checks.

## Authority and stopping point
Edit assigned files and run checks. Do not commit, push, or merge.
Return the verified implementation and remaining limitations for review.
```

## Execution methods

The assignment describes the outcome and boundaries; the command selects the method:

- Build implements the assigned scope incrementally. Default: one task, then feedback. Multiple tasks require an explicitly authorized whole-plan/auto assignment; an assignment file listing tasks alone does not enable auto mode.
- Swarm divides an assignment into complementary child assignments, integrates them, and verifies the parent acceptance criteria. Child scope and permissions cannot exceed the parent; specify owned files/interfaces and report destinations.
- Arena gives independent candidates the same assignment/baseline, compares their actual results against agreed criteria, and synthesizes a verified result. Candidate-specific workspace/output paths differ without changing the shared outcome.

Assess suitability before dispatch. A tightly coupled task may offer no useful swarm split; an arena may be disproportionate. Explain the mismatch and recommend the simpler method rather than manufacturing parallel work. Switching methods cannot broaden permissions or remove the stopping point. Parallel methods need participant workspace bindings plus an explicit parent/integration destination; the assignment's target is not a shared writable directory for every agent.

Return a result against the assignment: delivered artifacts/changes and workspace/commit references, acceptance evidence with actual checks/results, unresolved issues, and whether the stopping condition was reached. A child result is input to parent verification, not automatic completion or human acceptance. Preserve results and decisions in existing task artifacts for handoff when needed; a separate result file or workflow database is not required.
