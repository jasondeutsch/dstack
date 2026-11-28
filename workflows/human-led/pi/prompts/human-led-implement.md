---
description: Execute one explicitly authorized P-ID against the selected approved design, then stop.
---
Requested P-ID: $1
Additional direction: $@

Read follow-plan/SKILL.md under the bundled skill root and the selected spec.md, plan.md, and progress.md. These documents are Markdown; do not use HTML helpers. Confirm the actual worktree/branch, approved document revisions, requested P-ID, and its prerequisites. Ask about missing/conflicting authorization; the prompt, selection, and checkpoint do not independently grant design approval. A human invoking this prompt with a P-ID assigns that task only when the design approval is already explicit and applicable.

Implement only that P-ID using project conventions, relevant language methods, and the assigned verification procedure. Raise required scope/design decisions. Use project-verification for an assigned application run, performance-measurement for performance work, and ci-diagnostics for an assigned CI failure. Loading a method does not authorize installing tools or creating a new harness.

Self-review the diff; execute the task's checks and report actual results, AC coverage, unresolved issues, and expected reproduction failures separately. Preserve prior decisions/evidence in progress.md. Do not change approved requirements, commit, delegate, or start another task. Stop for human feedback.
