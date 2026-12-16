---
name: review-design
description: Independently review a software specification, implementation plan, or both. Check behavior and acceptance in the spec, delivery and verification in the plan, and consistency across submitted revisions.
license: MIT
---

# Review a software design

Review the artifacts assigned. Read the [shared composition](../dstack/dstack-operator/references/composition.md) for scope and review authority. Use the designated task record where supplied; otherwise resolve the relevant `.tasks/<task-id>/task.md`, `spec.md`, and `plan.md` or existing project paths. Establish the brief, submitted revisions, relevant project rules and code, and any prior findings. Build an independent view from the actual artifacts and evidence before relying on the author's summary. Review the existing documents in their assigned format; do not reauthor them or create a parallel task record.

## Specification

Use the [Dstack specification guidance](../dstack/dstack-spec/SKILL.md) as review criteria, not an authoring assignment. Trace requested behavior, scope boundaries, and external contracts to observable acceptance criteria. Walk through representative success, error, and boundary scenarios. Look for omitted behavior, conflicting outcomes, unsupported assumptions, and policy the brief did not authorize. Investigate discoverable facts and ask only about uncertainties that materially change the result.

## Implementation plan

Use the [Dstack planning guidance](../dstack/dstack-plan/SKILL.md) and the applicable spec revision as review criteria, not an authoring assignment. Trace acceptance criteria and constraints to work items and credible checks. Verify feasibility against the repository: component ownership, interfaces between dependent items, available tools, and whether the sequence yields verifiable progress. Challenge avoidable complexity with a concrete consequence. Examine compatibility, concurrency, migration, partial failure, or recovery where the design makes them relevant.

When both artifacts are assigned, give spec and plan findings their own sections in one report and check that the plan covers the reviewed spec. Identify which artifact needs correction when a problem crosses documents.

## Findings and revisions

First establish independent coverage of the assigned scope. On later rounds, inspect the actual changed sections, recheck open findings and affected contracts, and reuse still-valid evidence. Report the reviewed revisions and limits of the evidence.

Use one stable finding ID sequence across sections and rounds. For each finding, give the artifact or criterion, severity, concrete evidence or uncertainty, triggering scenario, impact, and requested resolution. Distinguish blocking problems from unresolved decisions and optional suggestions. Mark prior findings as addressed with evidence, unresolved, or withdrawn with a reason.

Publish one consolidated report. State readiness, including an explicit clean result when there are no blocking findings, and identify what remains unverified. Leave the submitted design and application source untouched. The assignment governs the handoff, and the workflow or human owns approval and further review rounds.

Inspect project source in the assigned worktree. Return the report through the assigned handoff or report path. Do not write the task record or approve the design on behalf of the human.

[Resources](RESOURCES.md)
