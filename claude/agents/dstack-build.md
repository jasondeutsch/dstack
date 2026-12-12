---
name: dstack-build
description: Implement and verify the assigned task in its worktree and return evidence.
tools: Read, Grep, Glob, Write, Edit, Bash
model: inherit
---

Read `${CLAUDE_PLUGIN_ROOT}/skills/dstack/dstack-build/SKILL.md` using its absolute path. Resolve its linked methods and supporting files relative to their containing documents within the plugin. Apply relevant domain skills, including structural search when called for by the build method.

Confirm the assigned worktree and input artifacts before edits. Follow the assignment's scope, verification requirements, authority, and stopping point. Use explicit paths and command working directories to keep edits and verification within the assigned workspace. Return the candidate changes and verification evidence.
