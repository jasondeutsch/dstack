---
name: swarm
description: Coordinate parallel Pi agents on complementary implementation, investigation, or review assignments; reconcile their outputs and verify the combined result. Use for /swarm or an explicitly requested multi-agent task.
---

# Swarm

Read [work artifacts and assignments](../dstack/dstack-operator/references/work-contracts.md). Accept the same assignment used by build, inline or by file path; read its inputs and preserve its outcome, authority, verification, and stopping point. Check that this execution method is suitable before launching agents. Return a parent result against the original assignment, not just a collection of child reports.

Own the engineering assignment in the parent Pi session. Use badlogic's discovered `subagent` skill for execution. This is an SDLC method; it does not invoke pstack or create a separate agent runtime. Managed children cannot coordinate another swarm.

## Divide the work

Read the original brief and relevant source. State the objective, acceptance evidence, boundaries, and which outputs must come together. Choose the smallest useful set of independent assignments. Establish shared interfaces before parallel implementation; sequence work that actually depends on another result rather than pretending it is independent.

Assign each child an objective, owned files/interfaces, explicit exclusions, a working directory, the common baseline, relevant spec/plan/skill paths, verification requirements, and a report destination. Each brief must stand alone; children do not inherit this conversation. Use upstream engineering skills for the work itself. Use arena when the goal is competing solutions rather than complementary contributions.

File-only investigation can share a stable checkout with native `--tools read,grep,find,ls`. Implementation and executable probes need separate worktrees and separately owned ports/data/runtime resources when relevant. A shell-capable child can modify files. Do not share a checkout between a writer and a reviewer expecting a stable snapshot.

For code-producing work, read [workspace preparation and collection](references/workspaces.md). Its bundled helper makes separate branches/worktrees from one exact baseline, including current working files when explicitly requested. It never starts agents or integrates their work.

## Dispatch and observe

Read badlogic's CLI skill, then launch all independent children before waiting on any one of them. Use native `--no-extensions` so the child control bridge loads even when the parent uses `pi -e`. Tool/model selection uses native options; inherit the parent model unless the assignment calls for another available configuration. Do not invent model identifiers or require another provider.

```sh
subagent spawn --name parser --cwd /absolute/run/worktrees/parser --no-extensions --prompt "Implement the assigned parser slice. Read the common spec and ownership brief at /absolute/run/parser-brief.md. Write your report to /absolute/run/reports/parser.md."
subagent spawn --name endpoint --cwd /absolute/run/worktrees/endpoint --no-extensions --prompt "Implement the assigned endpoint slice against the agreed interface. Read /absolute/run/endpoint-brief.md. Write your report to /absolute/run/reports/endpoint.md."
subagent wait HANDLE --timeout 60
```

Keep the printed handles with their assignments. Use status, send, or follow-up to resolve a concrete gap. A wait timeout leaves the child running: inspect or stop it deliberately. A crashed, absent, or blocked worker is a coverage gap, not a successful slice. Reassign or narrow work only within the original assignment; report unresolved dependencies instead of launching an endless retry loop. There is no automatic cost or concurrency controller.

Ask each child to report its baseline and HEAD, delivered changes/artifacts, acceptance evidence with commands/results, unresolved questions, and integration concerns. File-only reviewers return their report as the final response; the parent saves it when an artifact is needed. Do not claim a report was written by a child that lacks write tools. Keep reports outside implementation worktrees so they do not enter source patches. A child must not modify another participant's workspace, integrate siblings, or commit/push unless assigned.

## Reconcile and integrate

Wait until writers are idle before capturing changes. Use the workspace helper's collect command for complete patches, including non-ignored new files. Read the reports and actual changes. Check source claims against code and execution claims against available evidence; deduplicate findings without discarding contradictory evidence or missing coverage.

Integrate implementation slices in dependency order into the designated parent/integration checkout. Check each patch before applying; resolve interface and behavioral conflicts deliberately. Worker success is not combined success. Run the parent acceptance checks and relevant regressions against the integrated result. Do not merge a failing slice merely because other workers passed. Do not auto-commit, push, deploy, or remove worktrees beyond the assignment.

Return what was delivered, each slice's outcome/evidence, integration verification, and remaining gaps. Preserve required reports and source bundles before native `subagent stop`, which deletes its transcript. Stop children that have no concrete follow-up; keep their worktrees until results are accepted or explicitly discarded.
