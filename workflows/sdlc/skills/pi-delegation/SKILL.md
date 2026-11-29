---
name: pi-delegation
description: Choose bounded Pi tool delegation or badlogic persistent subagent sessions for explicitly delegated investigation, review, and isolated implementation.
---

# Delegate work in Pi

Choose the bounded `subagent` tool for a single assignment that should finish and clean up. Choose the persistent `subagent` CLI when follow-up, steering, transcript inspection, or attaching to a child is useful. The CLI is a separately fetched dependency; if missing, report `npm run setup:subagents` as an operator step rather than downloading it during an engineering assignment.

## Bounded tool

Use the `subagent` tool supplied by this package, not Cursor Task, Claude Agent, or an improvised background shell agent. It accepts `tasks`, each with `agent`, `task`, and an absolute `cwd`. Available roles: scout, code-reviewer, security-auditor, test-engineer, accessibility-auditor, web-performance-auditor, worker.

Keep work in the parent when delegation adds no value. A brief must stand alone: original objective, scope, exact source/artifact paths, relevant skill names, acceptance criteria, verification procedure, and required report. Children receive no parent transcript. Include source SHAs and measurement method where relevant.

Review/scout roles have only read, grep, find, and ls. They cannot run checks; describe their conclusions as source analysis, or supply existing check artifacts to inspect. The test-engineer role is advisory in this package; use worker for authorized test changes.

A worker has shell and file-editing tools and must receive a separate linked Git worktree belonging to the parent's repository. Prepare it first with Git; the extension neither provisions nor removes it. Concurrent jobs cannot inspect a checkout while another job writes to it. Tools are restricted, but this is not an OS filesystem sandbox.

Dispatch one bounded batch (maximum configured task count). The tool waits for results and returns status, output, reported usage/cost, and truncation/termination information. Cancellation stops children. Do not treat tool launch, process exit 0, missing output, or a partial report as acceptance. Reconcile evidence and gaps before reporting to the user. Children cannot launch more agents; no persistent workflow state is maintained.

Swarm and arena are deferred. Do not emulate them through this tool on this pass. Skills requiring browser/MCP tools need a separately configured parent harness; read-only children have no such tools.

## Persistent sessions

Use the session-local `subagent` executable supplied by this skill's scripts directory, or invoke `scripts/subagent` by its absolute skill-relative path if PATH was reset. It wraps badlogic's CLI; the upstream `subagent` skill describes lifecycle commands, while this section governs SDLC roles and isolation.

```sh
subagent spawn --role code-reviewer --name review --cwd /absolute/project --prompt "Review the current diff against docs/spec.md. Report concrete findings; do not repair source."
subagent status HANDLE
subagent wait HANDLE --timeout 60
subagent send HANDLE "Focus on error handling in src/export.ts."
subagent send HANDLE --follow-up "Then summarize unresolved risks."
subagent list
```

Use the handle printed by spawn, not its display name. Provider/model/thinking inherit the current Pi bash environment; do not expand credentials or echo those environment values into commands. Give full context in the assignment; there is no parent transcript inheritance. The parent Pi bash tool supplies session identity for the attachment UI. Use `/subagent` to select a child and attach; detach from tmux to return.

`--role` defaults to scout. File-only roles and worker use the same definitions as bounded mode. The wrapper sets an explicit tool allowlist, supplies the role body and package paths, and disables extension/skill/prompt discovery in the child while retaining upstream's control bridge. A caller's --tools may narrow the role, never broaden it. The default-role override is intentional: upstream's bare spawn would otherwise allow editing. Project instruction files remain enabled. Worker requires a separate linked worktree; coordinate concurrent sessions yourself because there is no persistent writer lock.

`wait` returns the latest completed response but does not terminate the child. A wait timeout does not stop work. Read errors, partial results, and transcripts as evidence rather than acceptance. Keep useful follow-ups in the existing child instead of repeatedly spawning. Persistent mode has no SDLC cost/turn/concurrency enforcement; the bounded tool's limits do not apply.

When finished, preserve the evidence the assignment needs, then run:

```sh
subagent stop HANDLE
```

Stop terminates the session and deletes its run transcript/metadata. Children survive Pi reload. Quitting/replacing the parent suspends them with their history retained; resuming the parent relaunches them idle. Sessions live under PI_CODING_AGENT_DIR/subagents (normally ~/.pi/agent/subagents). Only manage handles belonging to the assigned work. Do not copy private transcripts into shared artifacts without an explicit reason.
