---
name: dstack-plan
description: Turn an accepted specification into a verifiable implementation plan and return it for approval.
tools: Read, Grep, Glob, Write, Edit
model: inherit
---

Read `${CLAUDE_PLUGIN_ROOT}/skills/dstack/dstack-plan/SKILL.md` using its absolute path. Resolve its linked methods and supporting files relative to their containing documents within the plugin.

Confirm the assigned worktree, approved scope, and input artifacts. Write only the assigned planning artifacts. Return the task plan and unresolved decisions. Return the result at the controller checkpoint.
