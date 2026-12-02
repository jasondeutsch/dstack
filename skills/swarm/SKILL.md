---
name: swarm
description: Coordinate parallel Pi agents on complementary implementation, investigation, or review assignments; reconcile their outputs and verify the combined result. Use for /swarm or an explicitly requested multi-agent task.
---

# Swarm

Read [work artifacts and assignments](../dstack/dstack-operator/references/work-contracts.md). Accept the same assignment used by build, inline or by file path; read its inputs and preserve its outcome, authority, verification, and stopping point. Check that this execution method is suitable before launching agents. Return a parent result against the original assignment, not just a collection of child reports.

Own the engineering assignment in the parent Pi session. Use the pi-subagents tool and installed guide for execution. This is an SDLC method; it does not invoke pstack or create a separate agent runtime. A child coordinator requires explicit nested-delegation capability and sufficient inherited depth; ordinary workers remain leaves.

## Divide the work

Read the original brief and relevant source. State the objective, acceptance evidence, boundaries, and which outputs must come together. Choose the smallest useful set of independent assignments. Establish shared interfaces before parallel implementation; sequence work that actually depends on another result rather than pretending it is independent.

Assign each child an objective, owned files/interfaces, explicit exclusions, a working directory, the common baseline, relevant spec/plan/skill paths, verification requirements, and a report destination. Each brief must stand alone; children do not inherit this conversation. Use upstream engineering skills for the work itself. Use arena when the goal is competing solutions rather than complementary contributions.

File-only investigation can share a stable checkout with an inspected read-only profile/tool contract. Implementation and executable probes need separate worktrees and separately owned ports/data/runtime resources when relevant. A shell-capable child can modify files. Do not share a checkout between a writer and a reviewer expecting a stable snapshot.

For code-producing work, read [workspace preparation and collection](references/workspaces.md). Its bundled helper makes separate branches/worktrees from one exact baseline, including current working files when explicitly requested. It never starts agents or integrates their work.

## Dispatch and observe

Read the installed pi-subagents guide and tool schema. Activate delegation with `subagents_enable` if required by the installed release. Launch all independent children before waiting on their results. Use explicit cwd and deliberate fresh context, and supply the relevant SDLC method paths in each standalone assignment. Inherit the current model unless the assignment deliberately selects another configured model.

Example native tool calls (replace paths and preserve the parent's scope):

```js
subagent({agent: "worker", task: "Read /absolute/run/parser-assignment.md and its SDLC method; implement only that slice.", cwd: "/absolute/run/worktrees/parser", async: true, output: "/absolute/run/reports/parser.md", options: {context: "fresh"}})
subagent({agent: "worker", task: "Read /absolute/run/endpoint-assignment.md and its SDLC method; implement only that slice.", cwd: "/absolute/run/worktrees/endpoint", async: true, output: "/absolute/run/reports/endpoint.md", options: {context: "fresh"}})
```

Use the installed guide's wait/status mechanisms to observe completion. Inspect the actual agent profile/tool contract before dispatch. The runtime can persist final responses through output paths, including reports from file-only reviewers.

Keep returned run IDs with their assignments. Use status, steer for running children, or resume for eligible retained children to resolve a concrete gap. A wait timeout is not completion: inspect its status and any deadline before continuing. A crashed, absent, or blocked worker is a coverage gap, not a successful slice. Reassign or narrow work only within the original assignment; report unresolved dependencies instead of launching an endless retry loop. Use backend-provided limits when needed; SDLC adds no separate controller.

Ask each child to report its baseline and HEAD, delivered changes/artifacts, acceptance evidence with commands/results, unresolved questions, and integration concerns. File-only reviewers return their report as the final response; use the runtime output binding or save it in the parent. Distinguish runtime persistence from child file writes. Keep reports outside implementation worktrees so they do not enter source patches. A child must not modify another participant's workspace, integrate siblings, or commit/push unless assigned.

## Reconcile and integrate

Wait until writers are idle before capturing changes. Use the workspace helper's collect command for complete patches, including non-ignored new files. Read the reports and actual changes. Check source claims against code and execution claims against available evidence; deduplicate findings without discarding contradictory evidence or missing coverage.

Integrate implementation slices in dependency order into the designated parent/integration checkout. Check each patch before applying; resolve interface and behavioral conflicts deliberately. Worker success is not combined success. Run the parent acceptance checks and relevant regressions against the integrated result. Do not merge a failing slice merely because other workers passed. Do not auto-commit, push, deploy, or remove worktrees beyond the assignment.

Return what was delivered, each slice's outcome/evidence, integration verification, and remaining gaps. Preserve required reports and source bundles before stopping or cleaning up runs through pi-subagents. Stop children that have no concrete follow-up; keep their worktrees until results are accepted or explicitly discarded.
