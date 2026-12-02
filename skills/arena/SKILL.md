---
name: arena
description: Produce competing designs or implementations with independent Pi agents, compare them against task-specific criteria, synthesize a coherent result, and verify it. Use for /arena or an explicitly requested comparison of alternative solutions.
---

# Arena

Read [work artifacts and assignments](../dstack/dstack-operator/references/work-contracts.md). Accept the same assignment used by build, inline or by file path; read its inputs and preserve its outcome, authority, verification, and stopping point. Check that this execution method is suitable before launching agents. Return a parent result against the original assignment, not just a collection of child reports.

Use competing solutions when the shape of a design or implementation is consequential. The parent owns the comparison and synthesis; pi-subagents owns child execution. This skill implements the SDLC arena method for Pi. A child coordinator requires explicit nested-delegation capability and sufficient inherited depth. Do not substitute a vote for evidence.

## Establish a fair comparison

Read the brief and relevant repository facts. State the artifact/result required, constraints, acceptance checks, and evaluation criteria before seeing candidates. Distinguish hard eligibility requirements (such as correct behavior or compatibility) from tradeoffs (such as complexity or performance). A known violation of a hard requirement cannot be outweighed by a prettier design. For design work, assess feasibility and identify assumptions needing a probe; do not report an unimplemented design as runtime verified.

Choose at least two candidates and give them the same objective, baseline, constraints, relevant context, and verification expectations. They may explore different approaches. If intentionally varying an approach or model, label that difference; do not present the result as a controlled identical-brief comparison. Keep candidates independent until their initial outputs are complete.

For implementations, use separate worktrees from the same baseline. Read the [shared workspace helper](../swarm/references/workspaces.md), owned by the companion swarm skill included in this package:

```sh
python /absolute/dstack/skills/swarm/scripts/workset.py prepare \
  --repo /absolute/project --run-dir /absolute/project-arena \
  --kind arena --members candidate-a candidate-b integration
```

Choose --snapshot when the intended baseline includes uncommitted source changes. Integration is parent-owned, not another candidate. Design documents can instead use separate output directories; do not make every candidate overwrite a shared design file. Runtime resources also need separate ownership when candidates run the application.

## Generate candidates

Read the installed pi-subagents guide and tool schema; activate delegation if required. Launch candidates before waiting, with explicit cwd, deliberate fresh context, identical source assignments, and candidate-specific output paths. Supply the required SDLC method paths, since builtin profiles do not automatically inherit the skills catalog. Inherit the current model unless explicitly selecting another configured model.

```js
subagent({agent: "worker", task: "Read /absolute/project-arena/assignment.md and the referenced SDLC method. Produce candidate A independently.", cwd: "/absolute/project-arena/worktrees/candidate-a", async: true, output: "/absolute/project-arena/reports/candidate-a.md", options: {context: "fresh"}})
subagent({agent: "worker", task: "Read /absolute/project-arena/assignment.md and the referenced SDLC method. Produce candidate B independently.", cwd: "/absolute/project-arena/worktrees/candidate-b", async: true, output: "/absolute/project-arena/reports/candidate-b.md", options: {context: "fresh"}})
```

Select tools for the work. File-only inspection requires an inspected read-only profile/tool contract; producing artifacts or running checks requires the corresponding capabilities. Do not call shell access read-only. Candidates may not edit siblings or the integration workspace, and may not commit/push unless assigned. Candidate scope remains the user's scope.

Collect final responses through the backend's wait/status interface; inspect status after timeouts rather than assuming a dropout. With code candidates idle, use the helper's collect command to capture complete patches and reports, including new files. Use the runtime output binding or preserve final replies from file-only agents in the parent. Missing or failed candidates stay visible; fewer than two assessable candidates is an incomplete comparison. Repair a specific gap or report the limitation, rather than silently claiming consensus or indefinitely regenerating solutions.

## Judge and select

Compare actual artifacts, not just candidate summaries. Give a fresh judge the original objective, criteria, candidate labels, and immutable collection/artifact paths. A file-inspection judge cannot run tests; the parent must execute needed checks or assign a separate executable probe. Require evidence for each assessment and explicit unknowns. Use another provider when available and useful, but report the actual model setup; a fresh session is not proof of model diversity. Judge failure does not become agreement.

The parent reads every candidate and checks the judge's claims. Report a concise comparison by criterion, hard-requirement failures, missing evidence, and the reason for selecting a base. No candidate meeting the requirements is a valid outcome. Do not choose by majority vote, output length, or unsupported numerical precision.

## Synthesize and verify

For code, apply the selected captured patch into the designated integration worktree after checking it. Preserve candidates unchanged as evidence. Incorporate only specific improvements justified by the criteria; adapt them to one coherent design rather than combining entire competing patches. Resolve a design decision instead of averaging incompatible approaches. For design documents, produce one coherent recommendation with remaining validation needs.

Run acceptance checks and relevant regressions on the synthesized result, including interactions introduced by combining ideas. Candidate test results do not verify the synthesis. Diagnose failures, repair within scope, and recheck affected behavior; report when the result remains unverified or the assignment needs a new decision. Do not auto-commit, merge to the user's branch, push, or deploy beyond the assignment.

Return the chosen base and why, what was incorporated or rejected, the judge's contribution/limitations, actual final verification, and unresolved risks. Preserve required evidence before backend stop/cleanup; stop children without concrete follow-up. Keep worktrees until the outcome is accepted or explicitly discarded.
