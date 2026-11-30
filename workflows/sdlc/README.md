# SDLC for Pi

Engineering skills for Pi, with badlogic subagents. Dstack wraps Addy Osmani's methods and selects relevant pstack analysis within your assignment. The SDLC swarm and arena skills support parallel engineering work.

[Setup](SETUP.md) · [Sources and maintenance](upstream.md)

## Start work

From the project or worktree you want to change, run `pi -e /absolute/path/to/ai-eng/workflows/sdlc` for one session, or configure the package once and launch plain `pi`. See [launch and static configuration](SETUP.md). Supply the original brief, constraints, and relevant paths. Choose task documents appropriate to the work.

```text
/sdlc spec Add CSV export to the orders screen. Investigate first; write docs/export-spec.md and stop for review.
/sdlc plan Use docs/export-spec.md; write docs/export-plan.md with bounded tasks and verification. Stop for review.
/sdlc build Implement task 1 from docs/export-plan.md only; verify it, then stop for feedback. Do not commit.
/sdlc review Review the current diff against docs/export-spec.md and task 1; report findings without repairing code.
```

The spec, plan, build, and review commands select dstack wrappers. Each reads Addy's complete upstream command composition and brings in supporting methods when warranted. Build includes incremental implementation and TDD. Its default is one task, then feedback; an explicit `auto` assignment selects Addy's approved-plan mode. Upstream build includes commits by default, subject to your authorization; the example asks not to commit.

## Shared work contracts

[Work artifacts and assignments](skills/dstack/dstack-operator/references/work-contracts.md) defines the workflow terminology: a **brief** describes the desired outcome; a **specification** establishes behavior and acceptance; a **plan** defines design and ordered **tasks**; an **assignment** directs execution within stated scope and authority; a **result** returns changes/artifacts, evidence, and unresolved issues. Draft specifications, plans, and assignments do not imply approval.

The operator can prepare an assignment from agreed artifacts. Assignments can be inline or Markdown files, with outcome/scope, inputs, workspace, acceptance/verification, authority, and stopping point. The reference includes a small optional template. Commands accept natural language and paths; these are meaningful contracts, not a typed command parser.

Choose one execution method for an assignment:

```text
/sdlc build Execute assignments/export.md
/swarm Execute assignments/export.md
/arena Execute assignments/export.md
```

Build implements incrementally, swarm divides complementary work, and arena compares competing solutions. These are alternatives, not three sequential steps. The contract stays the same; scope and authority do not grow when changing methods. Build stops after one task unless whole-plan/auto execution is explicitly assigned. The operator assesses method suitability and resolves participant/integration workspaces before parallel execution.

## Dstack: the shared wrapper skills

The five skills live together in [skills/dstack](skills/dstack). They share one [composition policy](skills/dstack/dstack-operator/references/composition.md): preserve Addy's methods, customize task/worktree boundaries, and select supplements internally. You do not need to choose each supporting skill.

| Entry point | Wrapper | Composition |
| --- | --- | --- |
| `/operator <brief|assignment|question>` | [dstack-operator](skills/dstack/dstack-operator/SKILL.md) | Inspect current work, use Addy's lifecycle guide, and apply the appropriate wrapper or specialist. |
| `/sdlc spec <brief|assignment>` | [dstack-spec](skills/dstack/dstack-spec/SKILL.md) | Addy spec; pstack system investigation and architecture where feasibility needs it. |
| `/sdlc plan <specification|assignment>` | [dstack-plan](skills/dstack/dstack-plan/SKILL.md) | Addy planning; pstack design alternatives and impact analysis where relevant. |
| `/sdlc build <assignment> [auto]` | [dstack-build](skills/dstack/dstack-build/SKILL.md) | Addy build, including TDD and single-task/auto modes; specialists and impact checks as needed. |
| `/sdlc review <scope>` | [dstack-review](skills/dstack/dstack-review/SKILL.md) | Addy five-axis review; pstack indirect-contract and safety-assumption analysis as needed. |

Start with an objective when you want operator guidance and execution:

```text
/operator Help me deliver CSV export. Investigate this project, draft docs/export-spec.md, and stop for scope review.
/operator The design in docs/export-plan.md is approved. Implement task 1 only in this worktree, verify it, and stop for feedback. Do not commit.
/operator Assess the export change and its evidence. What remains before I can accept it? Do not edit files.
```

The operator executes an assigned scope; a question asking for advice remains advisory. It returns at the relevant scope/design decision or task-feedback boundary. Skill selection is internal; consequential human decisions remain visible. There is no persistent workflow controller or automatic progression through every stage.

All wrappers also work through `/skill:dstack-spec` and the other native Pi skill names. Bare `/operator` shows usage. Direct upstream skills remain available for focused work; the wrappers do not rewrite or replace their vendored instructions.

## Task worktree lifecycle

The operator owns task workspace setup, reuse, integration coordination, and authorized cleanup. For substantial new coding tasks it creates or reuses a task branch/worktree, reports the base and absolute path, and keeps task artifacts and assignments bound there across sessions. Small sequential edits may use an existing appropriate task branch. Direct `/sdlc spec`, `plan`, `build`, and `review` commands use the current or explicitly assigned workspace.

```text
/operator Start CSV export from origin/main. Prepare a task worktree, investigate, and draft the spec for review.
/operator Resume CSV export in /absolute/path/project-export. Reconcile the plan and Git state, then implement the next approved task only. Do not commit.
/operator Assess CSV export for integration into main. Report remaining checks; do not merge or push.
/operator The export is integrated. Remove its clean task worktree once you have verified the work is preserved; retain the branch.
```

The operator reads Addy's Git skill for these operations. It preserves unrelated dirty work and asks how to carry required uncommitted changes into a new worktree. Worktrees do not automatically provision dependencies or isolate ports/databases. Concurrent writers get separate workspaces; swarm/arena retain their existing helper.

Creating a worktree does not relocate Pi's session. The agent must target it explicitly with absolute paths/per-command cwd, or provide a command to restart Pi there if reliable targeting is unavailable. New sessions should normally start inside the task worktree.

The operator returns control for scope/design decisions, task feedback, and completed reviews. It performs integration and cleanup only within your authorization, verifies the integrated result, and retains worktrees until changes and needed evidence are preserved. Dirty worktrees are never force-removed. See the [operator skill](skills/dstack/dstack-operator/SKILL.md) for the full responsibility boundaries.

## Commits

Dstack explicitly applies Addy's [git-workflow-and-versioning](vendor/addy-agent-skills/skills/git-workflow-and-versioning/SKILL.md) before preparing or making commits, including build's per-task commits. The shared [commit policy](skills/dstack/dstack-operator/references/composition.md#commits) requires Conventional Commits (`type(optional-scope): description`), scoped staging, and reporting the resulting commit and verification. Project-specific requirements and your assignment take precedence. “Do not commit” remains effective; a message-only request does not create a commit.

This is skill guidance applied by the agent, not an installed Git hook. Raw upstream invocations bypass dstack's composition policy.

## Context and continuing work

Operator-driven execution maintains one task record, defaulting to `tasks/<task-id>/task.md` in the task worktree. It links the brief, specification, plan, assignments, results, workspace, decisions, and continuation context. The operator creates/reuses it before implementation, updates it at meaningful checkpoints, and returns its path with the next action. On resume, it reconciles the record with Git and evidence. Advice-only requests remain read-only.

The [task-record contract](skills/dstack/dstack-operator/references/task-record.md) documents the template, guarded update helper, parent-writer ownership, and preservation before worktree cleanup. The record is resumable context; it does not prove completion or grant authorization. Existing project record formats can be reused.

Use Addy's [context-engineering skill](vendor/addy-agent-skills/skills/context-engineering/SKILL.md) for project instructions, relevant context selection, context budgeting, and handoffs. The task record indexes this context without duplicating detailed artifacts.

At the start of unfamiliar work:

```text
/skill:context-engineering Review the existing project instructions and docs/export-spec.md. Identify the commands, conventions, source files, and missing context relevant to this change. Report gaps without editing project guidance.
```

To continue with an existing badlogic child, use native `subagent send HANDLE` or `--follow-up`; its history is retained until it is stopped. See [subagent lifecycle](#subagents-badlogic).

When moving to a fresh session, use the skill's [restartable session boundary guidance](vendor/addy-agent-skills/skills/context-engineering/SKILL.md#restartable-session-boundaries):

```text
/skill:context-engineering Prepare the CSV export work for continuation in a fresh session. Record the restart information defined by the skill in the existing task documents. Distinguish completed, unfinished, and unverified work. Do not implement further changes or commit.
```

Then, in the fresh Pi session opened in the same worktree:

```text
/skill:context-engineering Resume context from docs/export-spec.md and docs/export-plan.md. Read the recorded continuation information, reconcile it with actual files and Git state, and report the next task and verification gaps. Stop for my assignment.
```

Use the canonical task record and existing linked artifacts rather than creating duplicate handoff documents. Preserve needed information before `subagent stop`, which deletes the child's transcript. Addy defines what context to preserve and how to resume; badlogic manages the session lifecycle.

## Linear and external context

The packaged [linear-context skill](skills/linear-context/SKILL.md) reads issues through the official Linear MCP server using Pi's native MCP support. Configure the connection and OAuth sign-in using [Linear MCP setup](SETUP.md#linear-mcp-setup). A separately configured tool or CLI is also supported. The operator discovers the integration skill and consumes its results; dstack contains no Linear-specific routing or API implementation.

```text
/operator Use the Linear context skill to retrieve ENG-123 and ENG-124. Assess scope and dependencies, then prepare a specification assignment. Stop for review.
/skill:linear-context Retrieve ENG-123 with relevant requirements, decisions, and dependencies. Return source-linked context without updating Linear.
```

Issue IDs and URLs require an authenticated integration available to Pi. Without one, provide an exported issue file as the brief. The parent captures context once for swarm/arena and passes the same inputs to workers. Retrieving an issue does not authorize status updates, comments, or implementation; the current assignment determines the next action.

## Commands and upstream skills

Use `/operator <brief|assignment|question>` to start or continue work, or choose `/sdlc spec`, `/sdlc plan`, `/sdlc build`, or `/sdlc review` for a specific assignment. `/swarm` and `/arena` select the SDLC parallel-work skills. `/sdlc` shows help; `/sdlc agents` checks subagent availability.

Addy's skills are available through Pi's native `/skill:<name>` commands, for example `/skill:debugging-and-error-recovery`. Four pstack skills are also available directly: `/skill:architect`, `/skill:blast-radius`, `/skill:how`, and `/skill:why`. The rest of pstack is vendored as reference material; its original swarm and arena are deferred. Dstack can read relevant upstream methods internally without requiring you to invoke them.

`/sdlc skills [query]` lists bundled methods and their availability. Pi's normal skill commands apply a single upstream skill directly; they do not automatically apply dstack's composition or commit policy. Some upstream methods assume Cursor-specific capabilities; the shared [Pi compatibility note](extensions/pi-compatibility.md) explains the mapping.

## Swarm and arena

The SDLC [swarm](skills/swarm/SKILL.md) and [arena](skills/arena/SKILL.md) skills implement parallel execution methods for Pi and badlogic. [pstack's swarm](https://github.com/cursor/plugins/tree/main/pstack/skills/swarm) and [arena](https://github.com/cursor/plugins/tree/main/pstack/skills/arena) are prior art/reference work. The SDLC commands use the local implementations and badlogic execution backend.

**Swarm** assigns complementary work, reconciles outputs, and verifies the integrated result:

```text
/swarm Implement CSV export from docs/export-plan.md. Split independent parser and endpoint work against the agreed interface. Give writers separate worktrees, integrate into a dedicated worktree, run the acceptance checks, and report remaining issues. Do not commit or merge to my branch.
```

It also supports parallel investigations and reviews. Workers get standalone briefs and explicit ownership; failures and missing slices remain visible. File-only review can share a stable checkout. Code changes and executable probes use isolated worktrees and separately owned runtime resources where needed.

**Arena** develops competing solutions and synthesizes one result:

```text
/arena Implement docs/export-spec.md with two independent candidates from the same baseline. Compare correctness, cancellation, memory use, and maintainability. Judge the actual changes, integrate the selected base plus justified improvements, and verify the final implementation. Do not commit or merge to my branch.
```

For design work, ask for competing design documents and a recommendation instead. Criteria are established before candidates run. Independent judging is evidence to assess; it is not a vote that overrides failed acceptance checks. Additional model providers are optional, not required.

Both skills use native badlogic spawn/wait/send/stop. The parent coordinates the engineering work; no custom agent runner or workflow controller is introduced. The [shared workspace helper](skills/swarm/references/workspaces.md) creates branches/worktrees from one baseline and captures complete patches, including new files. It supports an explicit snapshot of uncommitted source work, preserves the source checkout/index, and never chooses winners, integrates patches, or removes worktrees.

Run `/swarm` or `/arena` without arguments for help, or `/skill:swarm` and `/skill:arena` to invoke the skills directly. `/sdlc swarm` and `/sdlc arena` remain available if direct command names collide. Preserve needed results before stopping children; retain worktrees until their changes are accepted or discarded. Authorize commits, merges, and external publication separately when those are wanted.

## Subagents: badlogic

Badlogic owns child execution, persistence, steering, attachment, and cleanup. SDLC loads that extension and makes its native CLI available in the current Pi process; it does not provide another runner, role registry, or execution policy wrapper.

Complete [subagent setup](SETUP.md#subagent-setup), then ask Pi:

```text
Use a subagent to review the current diff against docs/export-spec.md.
Restrict it to read, grep, find, and ls. Report findings without repairing code.
Keep the child available for one follow-up.
```

The agent uses upstream's own commands:

```sh
subagent spawn --name export-review --cwd /absolute/project --no-extensions --tools read,grep,find,ls --prompt "Review the current diff against docs/export-spec.md. Report findings without repairing source."
subagent status HANDLE
subagent wait HANDLE --timeout 60
subagent send HANDLE "Check cancellation and cleanup paths too."
subagent send HANDLE --follow-up "Summarize the remaining risks."
subagent list
```

Use the generated HANDLE, not the display name. These commands run through Pi's bash environment, which supplies the parent identity and selected model/thinking. Pass `--no-extensions` so badlogic explicitly loads its control bridge even when SDLC was loaded only in the parent with `-e`. This is an upstream flag, not a custom execution mode.

There are no SDLC `--role` names. Give the assignment directly. Optionally use native `--file` to supply an existing persona or specification; `/sdlc agents` lists available upstream persona files without registering or modifying them. Read badlogic's discovered `subagent` skill for its complete interface.

Tool selection is native badlogic behavior. Without `--tools`, its defaults include shell and file-editing tools. Use `--tools read,grep,find,ls` for file-only review. For implementation, the operator prepares or selects the workspace and passes its path with `--cwd`; independently assigned writers receive separate worktrees. The backend does not provision or lock worktrees. Shell access is not read-only or an OS sandbox.

Enter `/subagent` in Pi to select and attach to a child. Detach using tmux's detach key (normally Ctrl-b, then d); when the parent is inside tmux, upstream switches the client.

`wait` returns a reply but leaves the child alive; a wait timeout does not stop it. Children survive `/reload`. Parent quit/replacement suspends them, and resuming the parent relaunches them idle with their history. Runs normally live in `~/.pi/agent/subagents`. SDLC does not impose cost, turn, time, or concurrency budgets.

When finished, preserve any needed results and run:

```sh
subagent stop HANDLE
```

Upstream stop terminates the child and deletes its transcript and metadata.

## What takes precedence

The user assignment and project instructions govern scope and permissions. Dstack composes Addy's default methods with relevant pstack analysis; packaged helpers cover worktree inspection, project verification, CI diagnostics, and performance measurement. Upstream prose does not independently authorize installs, commits, external writes, or extra work. Existing approval remains applicable; do not repeatedly ask for it.

Child lifecycle is execution support; it does not select engineering stages or advance tasks. There is no stage machine, automatic progression, task scheduler, or workflow service. Tool allowlists restrict child capabilities; this is not an OS sandbox. Writable workers can affect files outside cwd through shell commands. Use trusted assignments and project isolation appropriate to the work.
