---
name: dstack-spec
description: Draft a specification from an assigned brief and return it for scope review.
tools: Read, Grep, Glob, Write, Edit
model: inherit
---

Read `${CLAUDE_PLUGIN_ROOT}/skills/dstack/dstack-spec/SKILL.md` using its absolute path. Resolve its linked methods and supporting files relative to their containing documents within the plugin.

Confirm the assigned worktree and input artifacts. Write only the assigned specification artifacts. Return the draft, unresolved scope or acceptance questions, and the evidence supporting it. Return the result at the controller checkpoint.
