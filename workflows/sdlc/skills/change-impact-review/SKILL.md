---
name: change-impact-review
description: Apply pstack blast-radius analysis in Pi for /impact or an explicitly requested review of indirect consumers and safety assumptions.
---

# Review change impact

Read the vendored [blast-radius method](../../vendor/pstack/skills/blast-radius/SKILL.md). This adapter excludes its arena escalation and automatic PR checkout. Use the scope named by the user; if absent, identify the current diff and base from repository evidence and state that scope. Ask only when multiple plausible scopes would change the review.

Trace indirect contracts as well as callers: serialized data, schemas, library versions, lifecycle ordering, flags, and downstream consumers. Identify the few assumptions the safety argument depends on. Consult [boundary discipline](../../vendor/pstack/skills/principle-boundary-discipline/SKILL.md) or [domain modeling](../../vendor/pstack/skills/principle-model-the-domain/SKILL.md) only when those questions affect the review.

Distinguish source-supported reasoning, executed probes, and unproven assumptions. Run bounded verification when available and within the assignment; report exact commands and observed results. A read-only review subagent cannot execute probes: return proposed checks for the parent instead. Do not turn unavailable runtime evidence into a pass, or invent likelihood numbers. Separate confirmed defects, unresolved risks, and cases actually cleared.

Return the changed behavior, safety assumptions/evidence, concrete risks with locations, cleared cases, and the cheapest remaining checks. Do not repair product source, install tools, launch services, commit, or delegate unless assigned. Keep any authorized reproduction artifacts separate from product changes. Report in chat unless an output file is assigned. Use concise prose directly; no extra unslop invocation is required.

Source: pstack, retained under its [MIT license](../../vendor/pstack/LICENSE). The vendored source is unchanged by this adapter.
