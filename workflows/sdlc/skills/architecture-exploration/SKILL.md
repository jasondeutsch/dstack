---
name: architecture-exploration
description: Apply pstack's architecture exercise in Pi when /architect is invoked or competing module and interface designs are explicitly requested.
---

# Explore an architecture

Read the vendored [architect method](../../vendor/pstack/skills/architect/SKILL.md). This adapter replaces its arena escalation and ongoing implementation loop: compare designs in the current session, report the recommendation, then stop. Use our local arena skill for a separately assigned competing-design comparison; this method does not automatically launch it.

Ground the comparison in the assigned requirements and actual repository. Show two credible shapes with interfaces, state ownership, dependencies, and the compatibility/failure constraints relevant to the change. Explain why the recommended shape fits; identify consequential decisions the requirements do not settle. Do not invent requirements or expand the project to justify a redesign.

For state-model questions, consult [model the domain](../../vendor/pstack/skills/principle-model-the-domain/SKILL.md). For adapters and validation, consult [boundary discipline](../../vendor/pstack/skills/principle-boundary-discipline/SKILL.md). Read these only when relevant, not as extra mandatory phases.

Return the comparison and recommendation in chat, or write only the design artifact explicitly assigned. Do not implement, start planning tasks, or delegate automatically. Project instructions and the assignment govern permissions; upstream prose adds no authority.

Source: pstack, retained under its [MIT license](../../vendor/pstack/LICENSE). The vendored source is unchanged by this adapter.
