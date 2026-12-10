# Claude Code portability plan

This document proposes Claude Code support for dstack. The first milestone is an interactive workflow with native subagents and MLflow tracing. Controller-owned dispatch, unattended Linear delivery, and Pi Observe support are follow-on work. This directory contains design documentation only.

## Shared workflow and Claude Code packaging

The canonical workflow lives in [dstack skills](../skills/dstack/), [prompt templates](../prompts/), the [source catalog](../config/sources.json), and the [task record contract](../skills/dstack/dstack-operator/references/task-record.md). Package those materials for Claude Code and preserve their relative references, source attribution, and licenses. Keep tool mappings and entry points in the Claude-specific package. Treat the current [Pi installer](../pi/install-ext.sh) and [Pi compatibility guide](../pi/compatibility.md) as references for existing behavior.

| Area | Proposed Claude Code support |
| --- | --- |
| Skills and prompts | Expose the stage skills, the standalone operator skill, and useful shared prompts through a Claude Code plugin. Verify invocation names and cross-skill references in an installed plugin. |
| Git and task records | Reuse worktree ownership, assignment boundaries, `task.md`, evidence, and handoff conventions. Exchange task state through the existing records so either harness can resume. |
| Verification | Reuse project-owned commands and evidence. A project-configured ast-grep check, if adopted, would use the same rules and command under either harness. |

[Claude Code plugins](https://code.claude.com/docs/en/plugins/overview) · [Claude Code skills](https://code.claude.com/docs/en/skills)

## Subagents, swarm, and arena

Port the role instructions from the [Pi profiles](../pi/profiles/) into native Claude Code subagent definitions. Give each child a bounded assignment with its workspace, inputs, authority, stopping point, and result requirements. Claude Code's `skills` field preloads skill bodies. Select only the skills needed at startup and verify that other referenced guidance resolves when needed.

| Role | Intended tool access | Expected result |
| --- | --- | --- |
| Spec | Read project files and edit assigned spec artifacts | Draft specification for scope review |
| Plan | Read project files and edit assigned planning artifacts | Implementation plan for approval |
| Build | Read and edit in the assigned workspace and run verification | Candidate changes and verification evidence |
| Review | Read and search the reviewed candidate and evidence | Findings and evidence gaps, tied to the reviewed state |

Run independent review in a fresh context and verify the effective tool restrictions. Claude Code can create isolated worktrees for subagents. Where dstack already assigned a worktree, confirm that the runner operates on that exact workspace. In particular, a fresh clone of the branch does not guarantee access to uncommitted candidate changes.

[Swarm](../skills/swarm/) and [arena](../skills/arena/) can reuse their assignment and integration contracts. A Claude adapter would handle child launches, waiting and cancellation, and collection of results. Verify isolated writers and evidence preservation before enabling parallel execution.

[Claude Code subagents and worktree isolation](https://code.claude.com/docs/en/sub-agents)

## Operator dispatch

The standalone skill provides an initial manual workflow. For parity with [Pi's operator controller](../pi/extensions/operator.ts), extract the stage-selection logic so both harnesses use the same rules. A Claude-specific entry point would collect a structured assessment in read-only intake, pass it to the controller, and run the selected stage with its assigned workspace and checkpoint. A readiness question or pending approval ends at intake. The controller dispatches at most one stage per invocation.

Use Claude Code permissions and hooks for the tool limits. Evaluate a runner based on the Claude Agent SDK if the interactive entry point cannot reliably control stage lifecycle and tool access. Verify that a stage completion, failure, cancellation, or workspace mismatch returns control without opportunistically starting another stage.

[Claude Code hooks](https://code.claude.com/docs/en/hooks) · [Claude Agent SDK overview](https://platform.claude.com/docs/en/agent-sdk/overview)

## Observability

| Component | Reuse and adaptation |
| --- | --- |
| MLflow | Reuse dstack's [MLflow server](../observability/mlflow/README.md) with the upstream Claude Code tracing plugin. Verify that a parent and its delegated reviewer appear in the intended experiment with tool activity and token usage. Use shared repository, branch, task, and role tags where the integrations expose them. Compare emitted fields before relying on existing Pi filters for Claude traces. |
| Pi Observe | Reuse the [Rust viewer and reports](../observability/pi-observe/README.md) if a Claude capture adapter can produce compatible journals. The inspector needs a Claude transcript adapter because it currently reads Pi session data. Validate token, context, and tool-event coverage before claiming report parity. |

[MLflow tracing for Claude Code](https://mlflow.org/docs/latest/genai/tracing/integrations/listing/claude_code/) · [Claude Code hooks and event data](https://code.claude.com/docs/en/hooks)

## Linear

Use Claude Code's MCP support for interactive Linear issue lookup. The [dstack Linear watcher](../linear/README.md) currently launches Pi for unattended delivery and fresh review. A Claude execution backend would run those stages in the assigned worktree and return the same evidence for the watcher's eligibility, candidate integrity, and publication checks. Verify the backend in a disposable repository before enabling draft PR publication.

[Claude Code MCP configuration](https://code.claude.com/docs/en/mcp)

## Proposed rollout

1. Package the shared skills and prompts, define the four Claude subagents, and connect the existing MLflow server. Verify a representative build and independent review, including installed skill resolution, reviewer tool restrictions, and parent-child trace visibility.
2. Add controller-owned stage dispatch and parallel delegation. Verify the same task can pause and resume across Pi and Claude Code using its existing task record.
3. Add unattended Linear execution and assess Pi Observe support against the Claude events and transcripts available in practice.
