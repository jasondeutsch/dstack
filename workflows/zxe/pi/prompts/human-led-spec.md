---
description: Draft a repository-grounded Markdown specification for the selected task; stop for scope review.
---
Read author-spec/SKILL.md under the bundled skill root identified in the human-led session context. Use its engineering method, but the assigned output is Markdown: no HTML renderer. If no task is selected, ask the user to select one first.

Use the original user brief and selected task documents. Inspect actual instructions, relevant code, callers, checks, and existing decisions. Separate evidence from assumptions. Ask only about consequential unknowns that change required behavior, scope, or compatibility. For a bug establish actual/expected behavior and reproduction; for other types preserve their specific verification obligations.

Write the selected spec.md, using its template proportionally: problem/scope, scenarios, observable AC- criteria, sourced constraints, interfaces, and unresolved questions. Retain stable IDs and increment its revision when changing an existing document. Update progress.md with actual findings and next action: human scope review. Do not implement, approve the design, commit, or advance tasks. Stop for feedback.
