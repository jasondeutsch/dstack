# SDLC for Pi

Engineering skills for Pi, with badlogic subagents. Addy Osmani's methods drive ordinary work; pstack is an explicitly selected reference collection. Our swarm and arena skills coordinate parallel engineering work through badlogic.

[Setup](SETUP.md) · [Sources and maintenance](upstream.md)

## Start work

From the project or worktree you want to change, run `pi -e /absolute/path/to/ai-eng/workflows/sdlc` for one session, or configure the package once and launch plain `pi`. See [launch and static configuration](SETUP.md). Supply the original brief, constraints, and relevant paths. Choose task documents appropriate to the work.

```text
/sdlc spec Add CSV export to the orders screen. Investigate first; write docs/export-spec.md and stop for review.
/sdlc plan Use docs/export-spec.md; write docs/export-plan.md with bounded tasks and verification. Stop for review.
/sdlc build Implement task 1 from docs/export-plan.md only; verify it, then stop for feedback. Do not commit.
/sdlc review Review the current diff against docs/export-spec.md and task 1; report findings without repairing code.
```

Review scope and design before assigning implementation. Use explicit task assignments when you want one task at a time. These shortcuts select upstream **skills**, not Addy's separate command implementations: `/sdlc build` does not import `/build auto` or its commit loop.

## Operator assistance

Use our [SDLC operator skill](skills/sdlc-operator/SKILL.md) when you want help deciding how to drive the work:

```text
/operator Help me deliver CSV export for this project. Inspect the current context, identify the important decisions and risks, and recommend the next assignment.
/operator Assess docs/export-spec.md and docs/export-plan.md. What needs resolving before implementation? Give me the next command to use.
/operator Review the available evidence for the export change. What remains before I can accept it?
```

The operator inspects relevant artifacts and Git state, distinguishes verified results from claims, and recommends one actionable command/prompt with its rationale. It discovers methods and bindings from configuration and skill metadata. Engineering methods remain with their source skills; badlogic handles agent execution.

Operator assistance is advisory by default. Asking it to perform the recommended action assigns that scope without authorizing automatic progression through the rest of the lifecycle. It adds no memory store, mandatory document format, or approval state machine. You can also use `/skill:sdlc-operator`; bare `/operator` shows help.

## Context and continuing work

Use Addy's [context-engineering skill](vendor/addy-agent-skills/skills/context-engineering/SKILL.md) for project instructions, relevant context selection, context budgeting, and handoffs. SDLC adds no separate memory system or handoff format.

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

Use existing task artifacts rather than creating a mandatory extra document. Preserve needed information before `subagent stop`, which deletes the child's transcript. Addy defines what context to preserve and how to resume; badlogic manages the session lifecycle.

## Select a method

| Command | Use |
| --- | --- |
| `/sdlc` | Command guide. |
| `/operator <objective or question>` | Assess the work, identify quality/evidence gaps, and suggest the next assignment. |
| `/sdlc spec <brief>` | Requirements investigation and specification. |
| `/sdlc plan <assignment>` | Design/task breakdown with verification. |
| `/sdlc build <task>` | Incremental implementation of the assigned scope. |
| `/sdlc review <scope>` | Code review and quality assessment. |
| `/sdlc debug <failure>` | Reproduction and diagnosis. |
| `/architect <scope>` | Compare architectural alternatives before implementation. |
| `/impact <scope>` | Review indirect consumers and safety assumptions. |
| `/explain <question>` | Explain subsystem structure and runtime flow. |
| `/rationale <question>` | Investigate recorded design decisions. |
| `/sdlc skills [query]` | Search skill names/descriptions; show source, loading status, and invocation. |
| `/sdlc use <source:name> <assignment>` | Apply another packaged method explicitly. |
| `/sdlc agents` | Badlogic readiness and optional upstream persona files. |
| `/swarm <assignment>` | Parallel implementation, investigation, or review with integration and verification. |
| `/arena <assignment>` | Competing designs or implementations, evidence-based selection, and synthesis. |

For example:

```text
/sdlc use addy:api-and-interface-design Review the proposed contract in docs/export-spec.md for compatibility and error behavior.
/sdlc use local:worktree-status Inspect this repository's worktrees; report changes and binding discrepancies.
/impact Inspect indirect consumers of the current change; report concrete regression risks without editing.
```

The catalog reads each skill's own `name` and `description`; it does not maintain a separate description database. Filter it with `/sdlc skills security` or `/sdlc skills architecture`. Each result includes its source-qualified ID, description, loading status, and invocation. Statuses mean: `loaded` is advertised by the Pi package; `reference` is available through explicit selection; `backend` is supplied by the installed agent backend; `deferred` is not callable.

Source directories, optional sources, command-to-skill bindings, and deferred IDs live in [config.json](config.json). To advertise a new source automatically, also include its directory in the Pi manifest's skills list. No command handler branches on individual skill names. The configured pstack collection remains reference material; its Cursor-only features are not installed. The original pstack swarm/arena entries remain deferred; `/swarm` and `/arena` select our own skills.

## Architecture and focused review

The four direct commands load [local Pi adapters](skills/) that reference the unchanged pstack methods. They do not require `/sdlc use`:

```text
/architect Compare two designs for docs/export-spec.md. Include interfaces, state ownership, failure handling, and compatibility. Write docs/export-design.md; stop for review.
/impact Review the current diff against docs/export-spec.md. Trace indirect contracts, execute bounded checks within scope, and mark unproven safety assumptions. Do not repair source.
/explain How does order export flow from the route through persistence? Cite the relevant entry points and boundaries.
/rationale Why did order export use a queue? Investigate commits and available decision records; separate documented reasons from inference.
```

Use architecture exploration before Addy's planning method when design choices matter. Use impact review alongside general code review for indirect regressions. Domain modeling and boundary discipline are optional references within these adapters. These focused methods do not automatically launch parallel work.

`/explain` uses one badlogic child with file-inspection tools and checks its returned evidence; it falls back to direct inspection if delegation is unavailable. `/rationale` uses the parent session's existing Git/history tools. `/impact` distinguishes source analysis from executed proof: file-only reviewers propose probes, while an appropriately authorized parent or worker runs them. Reports stay in chat unless an output file is assigned.

Bare commands or `--help` show usage without starting a model turn. If another extension or prompt uses a direct command name, startup warns and `/sdlc help` lists the conflict. Pi disambiguates extension duplicates (for example `/architect:1`); `/sdlc architect`, `/sdlc impact`, `/sdlc explain`, and `/sdlc rationale` remain explicit SDLC alternatives. Remove or rename the conflicting resource to restore the bare name.

## Swarm and arena

These are our own [swarm](skills/swarm/SKILL.md) and [arena](skills/arena/SKILL.md) skills, written for Pi and badlogic. [pstack's swarm](https://github.com/cursor/plugins/tree/main/pstack/skills/swarm) and [arena](https://github.com/cursor/plugins/tree/main/pstack/skills/arena) are prior art/reference work. Our commands do not execute those skills or depend on Cursor's Task tool or model configuration.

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

Tool selection is native badlogic behavior. Without `--tools`, its defaults include shell and file-editing tools. Use `--tools read,grep,find,ls` for file-only review. For implementation, prepare a separate worktree and pass its path with `--cwd`; coordinate concurrent writers yourself. The backend does not provision or lock worktrees. Shell access is not read-only or an OS sandbox.

Enter `/subagent` in Pi to select and attach to a child. Detach using tmux's detach key (normally Ctrl-b, then d); when the parent is inside tmux, upstream switches the client.

`wait` returns a reply but leaves the child alive; a wait timeout does not stop it. Children survive `/reload`. Parent quit/replacement suspends them, and resuming the parent relaunches them idle with their history. Runs normally live in `~/.pi/agent/subagents`. SDLC does not impose cost, turn, time, or concurrency budgets.

When finished, preserve any needed results and run:

```sh
subagent stop HANDLE
```

Upstream stop terminates the child and deletes its transcript and metadata.

## What takes precedence

The user assignment and project instructions govern scope and permissions. Addy's methods are the default; our helpers cover worktree inspection, project verification, CI diagnostics, and performance measurement. pstack methods are explicitly selected. Upstream prose does not independently authorize installs, commits, external writes, or extra work. Existing approval remains applicable; do not repeatedly ask for it.

Child lifecycle is execution support; it does not select engineering stages or advance tasks. There is no stage machine, automatic progression, task scheduler, or workflow service. Tool allowlists restrict child capabilities; this is not an OS sandbox. Writable workers can affect files outside cwd through shell commands. Use trusted assignments and project isolation appropriate to the work.
