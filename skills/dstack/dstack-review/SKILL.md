---
name: dstack-review
description: Review assigned changes and acceptance evidence using Addy five-axis review, enhanced with pstack indirect-impact and architectural analysis. Report findings without source repair.
---

# Dstack review

Accept a review assignment identifying the changes and their specification/tasks. Return a review result and evidence gaps; reviewing does not authorize source repair.

Include the shared review-provenance fields in the result: scope/revision and working state, reviewer/session and model when known, self-review or separate-session review, capabilities, and executed/unavailable checks. Do not label a model switch in the implementing session as independent review.

Read [composition](../dstack-operator/references/composition.md), then Addy's full [review command](../../../vendor/addy-agent-skills/commands/review.toml) and [code-review-and-quality](../../../vendor/addy-agent-skills/skills/code-review-and-quality/SKILL.md) skill, including the specialist methods required by that composition.

Establish the exact diff/commits, spec/task scope, and verification evidence. Review correctness, readability, architecture, security, and performance using the upstream method. Apply pstack [blast-radius](../../../vendor/pstack/skills/blast-radius/SKILL.md) when indirect contracts or safety assumptions merit investigation; demonstrate the critical fact with real code when tools and scope permit. Use [how](../../../vendor/pstack/skills/how/SKILL.md)/[why](../../../vendor/pstack/skills/why/SKILL.md) to resolve unfamiliar flow or historical intent. Apply [architect](../../../vendor/pstack/skills/architect/SKILL.md) when a structural finding needs concrete alternatives, without expanding a code review into an unsolicited redesign.

For state-changing operations that can retry or restart, apply pstack's [Make Operations Idempotent](../../../vendor/pstack/skills/principle-make-operations-idempotent/SKILL.md). Check evidence that repeated runs and recovery after partial failures converge to the intended state. If concurrent actors can write the same state, apply [Separate Before Serializing Shared State](../../../vendor/pstack/skills/principle-separate-before-serializing-shared-state/SKILL.md). Check that ownership is explicit and that any necessary shared writes are serialized by the implementation. Report missing evidence under the review profile's tool limits.

## Evidence and finding resolution

Build an independent view from the source, tests, acceptance criteria, and candidate baseline before relying on the author's explanation. Read the [review method](references/review-method.md) when challenging material claims, grading evidence, or resolving findings across rounds. For risky indirect behavior, also read [change-impact guidance](references/change-impact.md). Trace existing protections before reporting a defect; use concrete counterexamples rather than a quota of findings.

On subsequent rounds, inspect the actual delta and tests, preserve finding IDs, and recheck open findings and affected invariants. Expand coverage if a repair changes scope; reuse still-valid evidence. Report a clean result when warranted, without implying exhaustive proof.

## Language-specific guidance

Identify the languages and domain from the exact candidate diff. For Go source, tests, module or Go-specific build changes, or changes to inputs that generate Go code, **read [Go review and verification evidence](references/go.md)** before evaluating the candidate. It includes mandatory review of Go ast-grep evidence. Load only applicable language references and the specialist skills they identify.

Apply [structural search](../../structural-search/SKILL.md) for other structural scan evidence or syntax-aware review questions. Return actionable findings to the operator for adjudication.

Read-only review means no source repair. Temporary executable probes may establish evidence within the assignment and project policy; do not present shell execution as an OS sandbox. If independent review is required but unavailable, disclose that limitation.

Return actionable, prioritized findings with real file/line references, verified/cleared risks, and remaining evidence gaps. Distinguish a passing check from a claim. Stop after the review; repairs and acceptance are separate assignments.
