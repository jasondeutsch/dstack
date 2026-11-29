---
name: dstack-review
description: Review assigned changes and acceptance evidence using Addy five-axis review, enhanced with pstack indirect-impact and architectural analysis. Report findings without source repair.
---

# Dstack review

Accept a review assignment identifying the changes and their specification/tasks. Return a review result and evidence gaps; reviewing does not authorize source repair.

Read [composition](../dstack-operator/references/composition.md), then Addy's full `review` command and code-review-and-quality skill, including the specialist methods required by that composition.

Establish the exact diff/commits, spec/task scope, and verification evidence. Review correctness, readability, architecture, security, and performance using the upstream method. Apply pstack blast-radius when indirect contracts or safety assumptions merit investigation; demonstrate the critical fact with real code when tools and scope permit. Use how/why to resolve unfamiliar flow or historical intent. Apply architect when a structural finding needs concrete alternatives, without expanding a code review into an unsolicited redesign.

Read-only review means no source repair. Temporary executable probes may establish evidence within the assignment and project policy; do not present shell execution as an OS sandbox. If independent review is required but unavailable, disclose that limitation.

Return actionable, prioritized findings with real file/line references, verified/cleared risks, and remaining evidence gaps. Distinguish a passing check from a claim. Stop after the review; repairs and acceptance are separate assignments.
