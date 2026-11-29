# SDLC for Pi

Portable engineering skills and bounded subagents. Addy Osmani's methods drive ordinary work; pstack is an explicitly selected reference collection. Swarm and arena integration is deferred.

[Setup](SETUP.md) · [Sources and maintenance](upstream.md)

## Start work

Launch `pi` inside the project or worktree you want to change. Supply the original brief, constraints, and relevant paths. This package does not create a task or require zxe's document format.

```text
/sdlc spec Add CSV export to the orders screen. Investigate first; write docs/export-spec.md and stop for review.
/sdlc plan Use docs/export-spec.md; write docs/export-plan.md with bounded tasks and verification. Stop for review.
/sdlc build Implement task 1 from docs/export-plan.md only; verify it, then stop for feedback. Do not commit.
/sdlc review Review the current diff against docs/export-spec.md and task 1; report findings without repairing code.
```

Review scope and design before assigning implementation. Use explicit task assignments when you want one task at a time. These shortcuts select upstream **skills**, not Addy's separate command implementations: `/sdlc build` does not import `/build auto` or its commit loop.

## Select a method

| Command | Use |
| --- | --- |
| `/sdlc` | Command guide. |
| `/sdlc spec <brief>` | Requirements investigation and specification. |
| `/sdlc plan <assignment>` | Design/task breakdown with verification. |
| `/sdlc build <task>` | Incremental implementation of the assigned scope. |
| `/sdlc review <scope>` | Code review and quality assessment. |
| `/sdlc debug <failure>` | Reproduction and diagnosis. |
| `/architect <scope>` | Compare architectural alternatives before implementation. |
| `/impact <scope>` | Review indirect consumers and safety assumptions. |
| `/explain <question>` | Explain subsystem structure and runtime flow. |
| `/rationale <question>` | Investigate recorded design decisions. |
| `/sdlc skills` | Complete source-qualified skill catalog. |
| `/sdlc use <source:name> <assignment>` | Apply another packaged method explicitly. |
| `/sdlc agents` | Available roles, tool restrictions, and execution limits. |

For example:

```text
/sdlc use addy:api-and-interface-design Review the proposed contract in docs/export-spec.md for compatibility and error behavior.
/sdlc use local:worktree-status Inspect this repository's worktrees; report changes and binding discrepancies.
/impact Inspect indirect consumers of the current change; report concrete regression risks without editing.
```

Pi discovers 26 Addy skills and nine local skills on demand. The 59 pstack skills are vendored and listed by `/sdlc skills`; they are not automatically advertised as competing defaults. Explicit selection loads their file through the command. Cursor setup, cloud agents, model rules, MCP tools, and automations are not installed. A pstack method requiring those capabilities may need later adaptation. `/sdlc use` rejects swarm and arena for now.

## Architecture and focused review

The four direct commands load [local Pi adapters](skills/) that reference the unchanged pstack methods. They do not require `/sdlc use`:

```text
/architect Compare two designs for docs/export-spec.md. Include interfaces, state ownership, failure handling, and compatibility. Write docs/export-design.md; stop for review.
/impact Review the current diff against docs/export-spec.md. Trace indirect contracts, execute bounded checks within scope, and mark unproven safety assumptions. Do not repair source.
/explain How does order export flow from the route through persistence? Cite the relevant entry points and boundaries.
/rationale Why did order export use a queue? Investigate commits and available decision records; separate documented reasons from inference.
```

Use architecture exploration before Addy's planning method when design choices matter. Use impact review alongside general code review for indirect regressions. Domain modeling and boundary discipline are optional references within these adapters. Swarm/arena escalation is excluded.

`/explain` requests one file-only scout and checks its returned evidence; it falls back to direct inspection if delegation is unavailable. `/rationale` uses the parent session's existing Git/history tools. `/impact` distinguishes source analysis from executed proof: file-only reviewers propose probes, while an appropriately authorized parent or worker runs them. Reports stay in chat unless an output file is assigned.

Bare commands or `--help` show usage without starting a model turn. If another extension or prompt uses a direct command name, startup warns and `/sdlc help` lists the conflict. Pi disambiguates extension duplicates (for example `/architect:1`); `/sdlc architect`, `/sdlc impact`, `/sdlc explain`, and `/sdlc rationale` remain explicit SDLC alternatives. Remove or rename the conflicting resource to restore the bare name.

## Delegate a bounded assignment

Request delegation in ordinary language:

```text
Use subagent with code-reviewer in /absolute/project to review the current diff.
Give it docs/export-spec.md and the changed paths. Source analysis only; do not repair code.
```

The parent calls `subagent` with a bounded batch:

```json
{"tasks":[{"agent":"code-reviewer","cwd":"/absolute/project","task":"Review the export changes against docs/export-spec.md. Read relevant source and return concrete findings with file locations; do not repair code."}]}
```

Roles: scout, code-reviewer, security-auditor, test-engineer, accessibility-auditor, web-performance-auditor, worker. Reviewer/scout roles get only `read`, `grep`, `find`, and `ls`. Test-engineer supplies advice; it does not write or run tests. Browser audits require existing artifacts or a separately configured parent harness. No browser/MCP integration is bundled.

Workers additionally get `bash`, `edit`, and `write`. First create a separate linked worktree, then assign its absolute root:

```sh
git worktree add -b task/csv-export ../project-csv-export main
cd ../project-csv-export
pi
```

That starts an ordinary parent session there. If delegating a **worker** from another Pi session, pass `/absolute/project-csv-export` as the worker's cwd. It must differ from the dispatcher's checkout and belong to the same repository. Keep the parent and other sessions from writing to that worktree while the worker runs. The extension rejects conflicting jobs within its own batch; it does not coordinate independent sessions.

Each child is a fresh Pi process: no inherited conversation, no recursive delegation, and only its assigned role and brief. It inherits the parent's selected model/thinking and existing credentials. Results report completion/failure, elapsed time, turns, input/output tokens, reported cost, and truncation. A child's report is evidence to assess, not task acceptance.

Default limits: four jobs per batch, two concurrent, ten minutes, 24 assistant turns, and $5 reported cost **per child**. Configure [config.json](config.json). Cost/turn stops occur at received assistant-message boundaries and can overshoot during an in-flight request; they are not provider billing caps. Cancellation terminates child process groups. Model-visible output is capped at 32,768 characters per child; truncation is marked. No persistent agent sessions or transcripts are saved by the bounded runner; persistent mode below has a different lifecycle.

## Persistent subagents with badlogic

Use persistent sessions when you want to steer an agent, ask follow-up questions, inspect its transcript, or attach to its Pi UI. The bounded `subagent` tool above remains the default for `/explain` and one-shot delegation. Its execution limits apply only to that tool.

Complete [persistent setup](SETUP.md#persistent-subagent-setup), reload Pi, then ask:

```text
Use a persistent code-reviewer named export-review in this worktree.
Review the current diff against docs/export-spec.md without repairing source.
Wait for the review and keep the child available for one follow-up.
```

The agent can run these commands through Pi's bash tool:

```sh
subagent spawn --role code-reviewer --name export-review --cwd /absolute/project --prompt "Review the current diff against docs/export-spec.md. Report findings without repairing source."
subagent status HANDLE
subagent wait HANDLE --timeout 60
subagent send HANDLE "Check cancellation and cleanup paths too."
subagent send HANDLE --follow-up "Summarize the remaining risks after that review."
subagent list
```

Replace HANDLE with the generated handle. Names are labels, not identifiers. The CLI inherits the current session's model, thinking, and identity. These examples are for Pi's bash environment; an unrelated terminal does not automatically have that context or the session-local CLI path.

Enter `/subagent` in Pi to select a child and attach to its interactive TUI. Detach with tmux's detach key (normally Ctrl-b, then d) to return; when the parent is already inside tmux, upstream switches the active tmux client.

SDLC's wrapper recognizes the [seven roles](agents/roles.json). It defaults to scout, restricts file-only roles to inspection tools, and requires a separate linked worktree for `--role worker`. It also supplies the role body and disables unrelated child extensions, skills, and prompt templates while retaining the control bridge. It does not create worktrees or lock them across independent sessions. Task-specific instructions and relevant skill paths belong in the brief.

`wait` returns a result and leaves the child alive. A timeout leaves it working. Persistent sessions are not subject to the bounded tool's cost, turn, time, or concurrency limits. Use status, steering, and stop deliberately. Once finished, preserve required evidence and run:

```sh
subagent stop HANDLE
```

Stop deletes the transcript and metadata. Until then, runs live under Pi's agent directory (`~/.pi/agent/subagents` by default). Children survive `/reload`; parent quit/replacement suspends them, and resuming the parent relaunches them idle with their history. Swarm and arena remain deferred.

## What takes precedence

The user assignment and project instructions govern scope and permissions. Addy's methods are the default; our helpers cover worktree inspection, project verification, CI diagnostics, performance measurement, and Pi delegation. pstack methods are explicitly selected. Upstream prose does not independently authorize installs, commits, external writes, or extra work. Existing approval remains applicable; do not repeatedly ask for it.

Persistent child lifecycle is execution support; it does not select engineering stages or advance tasks. There is no stage machine, automatic progression, task scheduler, or workflow service. Tool allowlists restrict child capabilities; this is not an OS sandbox. Writable workers can affect files outside cwd through shell commands. Use trusted assignments and project isolation appropriate to the work.
