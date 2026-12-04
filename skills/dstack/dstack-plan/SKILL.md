---
name: dstack-plan
description: Turn a specification into verifiable implementation tasks using Addy planning, with pstack architecture alternatives and impact analysis where needed.
---

# Dstack planning

Accept a specification or a planning assignment. Produce the design and task plan for review; preserve links to the source specification.

Resolve the canonical task directory before writing the plan or task list. Keep them with the assigned specification/task record unless an explicit project location applies; default to `.tasks/<task-id>/plan.md` and `todo.md` when needed. Preserve source-spec references and existing incomplete work.

Read [composition](../dstack-operator/references/composition.md), then Addy's full [planning command](../../../vendor/addy-agent-skills/commands/planning.toml) and [planning-and-task-breakdown](../../../vendor/addy-agent-skills/skills/planning-and-task-breakdown/SKILL.md) skill. Inspect the assigned spec and code before decomposing work. Keep source code unchanged.

If the design is unsettled and the change is non-trivial, apply pstack [architect](../../../vendor/pstack/skills/architect/SKILL.md): compare viable shapes, interfaces, module boundaries, and state ownership before finalizing tasks. Use [why](../../../vendor/pstack/skills/why/SKILL.md) for relevant historical constraints. When a change crosses consumers, formats, dependencies, or runtime boundaries, apply [blast-radius](../../../vendor/pstack/skills/blast-radius/SKILL.md) to identify safety assumptions and turn necessary proof into task verification. Record consequential decisions using Addy's [documentation-and-adrs](../../../vendor/addy-agent-skills/skills/documentation-and-adrs/SKILL.md) when a durable decision record is justified; do not create an ADR for every task.

For state-changing operations that can retry or restart, apply pstack's [Make Operations Idempotent](../../../vendor/pstack/skills/principle-make-operations-idempotent/SKILL.md). Define the expected state after a repeated run or an interruption and restart, and plan checks that prove convergence. If concurrent actors can write the same state, apply [Separate Before Serializing Shared State](../../../vendor/pstack/skills/principle-separate-before-serializing-shared-state/SKILL.md). Specify each actor's write ownership and any invariant that requires a single shared writer or serialized access.

Follow Addy's vertical slicing, dependencies, acceptance criteria, and verification expectations. Include integration and end-to-end acceptance where individual task success cannot prove the whole change. Reuse existing plans only when they describe this scope; do not overwrite unrelated unfinished work.

Before returning the plan for approval, check consequential implementation and test assumptions against the agreed specification, applicable project guidance, recorded decisions, and the relevant code. Cite the relevant evidence in the plan. Resolve material conflicts within the assignment or surface them as open decisions before presenting affected tasks as ready to implement.

Return the design and executable task plan for review, including unresolved decisions. Do not implement it as part of planning.
