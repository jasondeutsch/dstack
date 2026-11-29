---
name: sdlc-operator
description: Help the human drive SDLC by assessing current work, identifying quality and evidence gaps, and recommending concrete assignments using the configured skills. Use for /operator, next-step advice, or an explicit delivery-readiness assessment.
---

# SDLC operator

Assist the human in delivering the requested outcome. Make the next engineering decision easier: explain what is known, what matters next, and how to assign it. The human owns scope and acceptance. This skill owns operator assistance; engineering methods remain with the selected skills and agent execution remains with badlogic.

## Establish the actual situation

Read the user's objective, constraints, current assignment, and prior decisions. Inspect project guidance, relevant task artifacts, the actual working directory/branch, and Git changes as needed. Keep the toolkit checkout distinct from the target project or worktree. Use existing evidence before asking the human for information; ask only when an unresolved choice materially changes the work.

Distinguish requested behavior from a proposed solution, agreed scope from a new suggestion, and observed results from agent claims. Do not infer approval or completion from a status label, a checkpoint, or a child returning successfully. Honor decisions and permissions already given; do not repeatedly ask for confirmation.

## Discover the available methods

Read this package's [configuration](../../config.json). Its source directories, command bindings, optional sources, and deferred IDs define what the kit exposes. Read relevant SKILL.md names/descriptions from those sources, then the selected bodies when their method is needed. Do not load the entire library or maintain another list of skill capabilities here.

Before choosing the next lifecycle action, read the configured defaultGuide in full by resolving its source and skill name through configuration. Let that upstream guide define discovery, applicable skill sequences, and standing quality expectations. Use the responsibilities relevant to this task; do not turn its typical sequence into a mandatory checklist or replace it with an operator-authored pipeline. Additional configured methods supplement that baseline when useful or explicitly requested. If defaultGuide is absent, consult the default source's own discovery guidance; do not invent an equivalent lifecycle.

For ordinary lifecycle work, use the configured command binding and its exact command or skill target. Where no binding fits, select from defaultSource first. Treat these declarations as the routing contract; do not replace them with a similar-sounding method from another collection. Read the target's metadata and full prompt/body to establish its source and behavior rather than inferring either from a command's name.

Sources marked reference are opt-in material, not competing default workflows. Use one when the user explicitly selects it or configuration explicitly binds the requested command to it. You may explain a concrete benefit as an optional supplement, but do not silently substitute its planning, implementation, or coordination process for the configured default. Choose available specialists or parallel methods when the assignment benefits from them. Check compatibility and backend availability; never recommend a deferred entry as executable.

Before presenting the next command, resolve its exact entry in configuration and render it mechanically:

- Only `direct: true` permits `/name`.
- `direct: false` or an omitted direct field means `/sdlc name`.
- An unbound method uses `/sdlc use source:name`.

Check the displayed command against that entry, including its namespace, before returning it. Upstream documentation may show slash commands that this kit has not installed; do not copy their spelling. Identify the selected source and command or skill target ID briefly with the recommendation. Include the objective, scope, working directory/artifact paths, expected result, relevant verification, and stopping point in the assignment.

For a `command` binding, read the full upstream prompt from the source's configured command catalog and preserve its declared composition, modes, and dependencies. Do not replace it with one of its supporting skills or ask the human to restate practices already required by the prompt. For a `skill` binding, apply that skill directly. Source commands may specify default side effects; reflect their actual behavior and the user's existing constraints in the assignment rather than silently changing the method.

## Start a new task

A new task may begin with only a natural-language objective. Inspect the project and existing context, surface consequential scope or acceptance gaps, and recommend the first useful assignment from the configured methods. Do not assume a spec or plan exists, and do not require creating either when the task does not warrant it. Use the relevant source skill for requirements investigation and task preparation rather than inventing an operator-specific intake process.

## Assess the next useful action

Judge whether the next proposed action has enough intent, context, settled interfaces/decisions, and an achievable way to establish its result. Scale this judgment to the consequences and uncertainty of the change. A small understood correction need not acquire a specification ceremony; a risky integration cannot be accepted on a confident summary alone.

Trace material quality claims to evidence. Identify which acceptance expectations have been checked, what the results actually support, and what remains unverified or contradicted. Look for scope drift, unresolved dependencies, stale evidence after changes, and integration risks hidden by individual task success. Recommend the cheapest useful investigation, decision, review, or verification that resolves the material gap. Use the chosen engineering skill for the detailed practice rather than inventing a competing checklist.

When assessing readiness, state whether the evidence supports the requested outcome and what limits that conclusion. Do not substitute review consensus for a failing check or invent a numerical quality score. Acceptance and release decisions remain with the human under the project's existing process.

## Assist without taking over

By default, inspect and advise. Do not edit project artifacts, invoke downstream engineering commands, spawn agents, or advance stages merely because the user asks for guidance. If the user asks you to perform a recommended action, treat that as an assignment, apply the relevant method, and complete its authorized scope; do not ask them to approve the same instruction again. That assignment does not authorize the rest of an imagined lifecycle.

Give a concise, evidence-grounded assessment and one recommended next assignment as a copyable command/prompt. Explain the material reason for it and any decision the human needs to make. Offer alternatives only when there is a real tradeoff. Surface specific missing information or unavailable capabilities rather than a generic checklist of possible problems.

For session preparation or handoffs, use the available upstream context-engineering method. Reuse existing project/task artifacts; do not create an operator memory file, approval ledger, progress database, or workflow controller.
