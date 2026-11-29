---
name: explain-architecture
description: Apply pstack's architectural walkthrough in Pi for /explain or an explicitly requested explanation of subsystem structure, runtime flow, and ownership.
---

# Explain a subsystem

Read the vendored [how method](../../vendor/pstack/skills/how/SKILL.md). Replace its Cursor Task call with one SDLC `subagent` task using role `scout`, the current absolute working directory, and a standalone brief containing the user's question and relevant paths. Invoking /explain requests this single read-only delegation; it does not authorize a wider agent team. Use [Pi delegation](../pi-delegation/SKILL.md) for the tool contract.

Ask the scout for the entry points, runtime flow, component/state ownership, boundaries, and concrete source locations needed to answer the question. It has no shell or runtime verification tools. Do not ask it to execute checks or discover historical rationale from inaccessible Git metadata.

If subagents are unavailable, or this method is running inside a child, inspect files directly and say delegation was not used. Never attempt nested delegation. Check the returned explanation against its cited evidence; retain useful structure and correct unsupported claims rather than forwarding them unchecked. A failed child or missing coverage must remain visible.

Explain how the system works without changing code or creating documents unless requested. For why the design was chosen, use the rationale method instead of inventing historical intent from source.

Source: pstack, retained under its [MIT license](../../vendor/pstack/LICENSE). The vendored source is unchanged by this adapter.
