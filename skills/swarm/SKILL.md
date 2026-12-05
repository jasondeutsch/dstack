---
name: swarm
description: Coordinate parallel agents on complementary implementation, investigation, or review assignments. Reconcile their outputs and verify the combined result.
---

# Swarm

Read [work artifacts and assignments](../dstack/dstack-operator/references/work-contracts.md). Accept the same assignment used by build, inline or by file path; read its inputs and preserve its outcome, authority, verification, and stopping point. Check that this execution method is suitable before launching agents. Return a parent result against the original assignment, not just a collection of child reports.

The parent owns the engineering assignment. Confirm that the active harness supports parallel child execution. Give nested coordination only to an explicitly authorized child with the required tools and depth.

## Divide the work

Read the original brief and relevant source. State the objective, acceptance evidence, boundaries, and which outputs must come together. Choose the smallest useful set of independent assignments. Establish shared interfaces before parallel implementation; sequence work that actually depends on another result rather than pretending it is independent.

Assign each child an objective, owned files/interfaces, explicit exclusions, a working directory, the common baseline, relevant spec/plan/skill paths, verification requirements, and a report destination. Each brief must stand alone; children do not inherit this conversation. Use upstream engineering skills for the work itself. Use arena when the goal is competing solutions rather than complementary contributions.

File-only investigation can share a stable checkout with an inspected read-only profile/tool contract. Implementation and executable probes need separate worktrees and separately owned ports/data/runtime resources when relevant. A shell-capable child can modify files. Do not share a checkout between a writer and a reviewer expecting a stable snapshot.

For code-producing work, read [workspace preparation and collection](references/workspaces.md). Its bundled helper makes separate branches/worktrees from one exact baseline, including current working files when explicitly requested. It never starts agents or integrates their work.

## Dispatch and observe

Launch independent children before waiting. Use separate fresh contexts, explicit working directories, and the method and artifact paths each child needs. Inspect the tool capabilities before dispatch. For Pi launches, use the [Pi parallel launch guide](../../pi/parallel-launches.md).

Track run identifiers against their assignments when available. Inspect run state after a timeout or interruption. Treat crashed, absent, or blocked workers as coverage gaps. Reassign or narrow work within the original assignment, and report unresolved dependencies when the remaining work cannot be completed.

Ask each child to report its baseline and HEAD, delivered changes/artifacts, acceptance evidence with commands/results, unresolved questions, and integration concerns. File-only reviewers return their report as the final response; use the runtime output binding or save it in the parent. Distinguish runtime persistence from child file writes. Keep reports outside implementation worktrees so they do not enter source patches. A child must not modify another participant's workspace, integrate siblings, or commit/push unless assigned.

## Reconcile and integrate

Wait until writers are idle before capturing changes. Use the workspace helper's collect command for complete patches, including non-ignored new files. Read the reports and actual changes. Check source claims against code and execution claims against available evidence; deduplicate findings without discarding contradictory evidence or missing coverage.

Integrate implementation slices in dependency order into the designated parent/integration checkout. Check each patch before applying; resolve interface and behavioral conflicts deliberately. Worker success is not combined success. Run the parent acceptance checks and relevant regressions against the integrated result. Do not merge a failing slice merely because other workers passed. Do not auto-commit, push, deploy, or remove worktrees beyond the assignment.

Return what was delivered, each slice's outcome/evidence, integration verification, and remaining gaps. Preserve required reports and source bundles before stopping or cleaning up runs through the active harness. Stop children that have no concrete follow-up; keep their worktrees until results are accepted or explicitly discarded.
