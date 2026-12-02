---
name: dstack-spec
description: Investigate an assigned change and produce a reviewable specification using Addy spec with pstack architecture and system investigation when relevant.
---

# Dstack specification

Accept a brief or a specification-authoring assignment. Produce a draft specification for scope review; do not treat the brief as an approved design.

Before writing the first draft, resolve the canonical task directory and source authority under the shared composition contract. Default to `.tasks/<task-id>/spec.md` when no project or assigned path exists; write there from the start rather than relocating root-level drafts later.

Read [composition](../dstack-operator/references/composition.md), then Addy's full [spec command](../../../vendor/addy-agent-skills/commands/spec.toml) and its [spec-driven-development](../../../vendor/addy-agent-skills/skills/spec-driven-development/SKILL.md) skill. Follow its new/delta specification flow, using the user's artifact paths when supplied.

Use Addy's [interview-me](../../../vendor/addy-agent-skills/skills/interview-me/SKILL.md) or [idea-refine](../../../vendor/addy-agent-skills/skills/idea-refine/SKILL.md) when the desired outcome needs discovery. Resolve material behavior and acceptance gaps before freezing scope. For unfamiliar systems, apply pstack [how](../../../vendor/pstack/skills/how/SKILL.md); use [why](../../../vendor/pstack/skills/why/SKILL.md) when existing decisions constrain the change. When interfaces or state ownership affect feasibility, use [architect](../../../vendor/pstack/skills/architect/SKILL.md) to inform the spec without prematurely turning it into an implementation design.

Produce the scoped behavior, constraints, acceptance criteria, and open decisions through the upstream specification method. For changes, describe the current problem and expected behavior clearly. Return the specification for scope review; do not begin implementation from this assignment.
