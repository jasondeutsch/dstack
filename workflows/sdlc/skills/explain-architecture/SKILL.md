---
name: explain-architecture
description: Apply pstack's architectural walkthrough in Pi for /explain or an explicitly requested explanation of subsystem structure, runtime flow, and ownership.
---

# Explain a subsystem

Read the vendored [how method](../../vendor/pstack/skills/how/SKILL.md). Replace its Cursor Task call with one badlogic CLI child in the current working directory, a standalone brief containing the user's question and relevant paths, and native flags `--no-extensions --tools read,grep,find,ls`. Invoking /explain requests this single read-only delegation; it does not authorize a wider agent team. Read badlogic's discovered `subagent` skill for spawn, wait, and stop. Preserve the report before stopping, because upstream stop deletes the child transcript.

Ask the child for the entry points, runtime flow, component/state ownership, boundaries, and concrete source locations needed to answer the question. It has no shell or runtime verification tools. Do not ask it to execute checks or discover historical rationale from inaccessible Git metadata.

If subagents are unavailable, or this method is running inside a child, inspect files directly and say delegation was not used. Never attempt nested delegation. Check the returned explanation against its cited evidence; retain useful structure and correct unsupported claims rather than forwarding them unchecked. A failed child or missing coverage must remain visible.

Explain how the system works without changing code or creating documents unless requested. For why the design was chosen, use the rationale method instead of inventing historical intent from source.

Source: pstack, retained under its [MIT license](../../vendor/pstack/LICENSE). The vendored source is unchanged by this adapter.
