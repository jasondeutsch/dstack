# dstack

Engineering skills for Pi 1.7.0+, with pi-subagents delegation. Dstack wraps Addy Osmani's methods and selects relevant pstack analysis within your assignment. The SDLC swarm and arena skills support parallel engineering work.

[Setup](SETUP.md) · [Sources and maintenance](upstream.md) · [Repository utilities](scripts/README.md) · [Pi Observe installation](pi-observe/README.md#quick-start)

## Repository layout

```text
extensions/    Pi command interface and execution compatibility
skills/        Complete local skill library, including skills/dstack wrappers
vendor/        Reviewed Addy agent-skills and pstack sources
configs/pi/    Personal Pi configuration templates
templates/     Target-project guidance template
scripts/       Package maintenance and operator utilities
config.json    Skill sources, commands, and reviewed delegation backend
package.json   Pi package manifest
```

The repository root is the Pi package. Each local skill has one canonical copy under `skills/`; agent-called helpers remain bundled with the owning skill. The full local and vendored libraries are retained.

The Go skills cover implementation and review, [source comments](skills/coding-go-comments/SKILL.md), test design, concurrency and context, and verification of design and dependency claims. Use `/sdlc skills coding-go-` to list them or `/skill:coding-go-testing` to invoke an individual method. Skill-specific sources are recorded in each skill's `RESOURCES.md`. [Repository license notices](LICENSE)

## Start work

From the project or worktree you want to change, run `pi -e /absolute/path/to/dstack` for one session, or configure the package once and launch plain `pi`. See [launch and static configuration](SETUP.md). Supply the original brief, constraints, and relevant paths. Choose task documents appropriate to the work.

```text
/sdlc spec Add CSV export to the orders screen. Investigate first; write .tasks/ENG-123/spec.md and stop for review.
/sdlc plan Use .tasks/ENG-123/spec.md; write .tasks/ENG-123/plan.md with bounded tasks and verification. Stop for review.
/sdlc build Implement task 1 from .tasks/ENG-123/plan.md only; verify it, then stop for feedback. Do not commit.
/sdlc review Review the current diff against .tasks/ENG-123/spec.md and task 1; report findings without repairing code.
```

The spec, plan, build, and review commands select dstack wrappers. Each reads Addy's complete upstream command composition and brings in supporting methods when warranted. Build includes incremental implementation and TDD. Its default is one task, then feedback; an explicit `auto` assignment selects Addy's approved-plan mode. Upstream build includes commits by default, subject to your authorization; the example asks not to commit.

## Shared work contracts

[Work artifacts and assignments](skills/dstack/dstack-operator/references/work-contracts.md) defines the workflow terminology: a **brief** describes the desired outcome; a **specification** establishes behavior and acceptance; a **plan** defines design and ordered **tasks**; an **assignment** directs execution within stated scope and authority; a **result** returns changes/artifacts, evidence, and unresolved issues. Draft specifications, plans, and assignments do not imply approval.

The operator can prepare an assignment from agreed artifacts. Assignments can be inline or Markdown files, with outcome/scope, inputs, workspace, acceptance/verification, authority, and stopping point. The reference includes a small optional template. Commands accept natural language and paths; these are meaningful contracts, not a typed command parser.

Choose one execution method for an assignment:

```text
/sdlc build Execute .tasks/ENG-123/assignments/export.md
/swarm Execute .tasks/ENG-123/assignments/export.md
/arena Execute .tasks/ENG-123/assignments/export.md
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
/operator Help me deliver CSV export. Investigate this project, draft .tasks/ENG-123/spec.md, and stop for scope review.
/operator The design in .tasks/ENG-123/plan.md is approved. Implement task 1 only in this worktree, verify it, and stop for feedback. Do not commit.
/operator Assess the export change and its evidence. What remains before I can accept it? Do not edit files.
```

The operator executes an assigned scope; a question asking for advice remains advisory. It returns at the relevant scope/design decision or task-feedback boundary. Skill selection is internal; consequential human decisions remain visible. There is no persistent workflow controller or automatic progression through every stage.

All wrappers also work through `/skill:dstack-spec` and the other native Pi skill names. Bare `/operator` shows usage. Direct upstream skills remain available for focused work; the wrappers do not rewrite or replace their vendored instructions.

## Task worktree lifecycle

The operator owns task workspace setup, reuse, integration coordination, and authorized cleanup. At intake it inventories registered worktrees and records primary-checkout versus dedicated-worktree mode, the reason, the base and absolute path, known human/agent sharing, and runtime bindings. An appropriate primary checkout can support sequential work; independent live branches or concurrent writers generally need dedicated worktrees. It keeps assignments bound to that decision across sessions. Direct `/sdlc spec`, `plan`, `build`, and `review` commands use the current or explicitly assigned workspace.

```text
/operator Start CSV export from origin/main. Prepare a task worktree, investigate, and draft the spec for review.
/operator Resume CSV export in /absolute/path/project-export. Reconcile the plan and Git state, then implement the next approved task only. Do not commit.
/operator Assess CSV export for integration into main. Report remaining checks; do not merge or push.
/operator The export is integrated. Remove its clean task worktree once you have verified the work is preserved; retain the branch.
```

The operator reads Addy's Git skill for these operations. It preserves unrelated dirty work and asks how to carry required uncommitted changes into a new worktree. Worktrees do not automatically provision dependencies or isolate ports/databases. Concurrent writers get separate workspaces; swarm/arena retain their existing helper.

Creating a worktree does not relocate Pi's session. The agent must target it explicitly with absolute paths/per-command cwd, or provide a command to restart Pi there if reliable targeting is unavailable. New sessions should normally start inside the task worktree.

The operator returns control for scope/design decisions, task feedback, and completed reviews. It performs integration and cleanup only within your authorization, verifies the integrated result, and retains worktrees until changes and needed evidence are preserved. Dirty worktrees are never force-removed. See the [operator skill](skills/dstack/dstack-operator/SKILL.md) for the full responsibility boundaries.

Workspace observations are reconciled after human pauses and before commits/integration. External amendments or edits are preserved and investigated; affected verification or reviews must be reassessed. Temporary resources created by the assignment are cleaned up when safe and authorized, or recorded as retained with ownership and a reason. Unrelated stale worktrees are reported rather than automatically pruned. See [task workspace and delivery operations](skills/dstack/dstack-operator/references/task-operations.md).

Before an authorized push or PR publication, the operator refreshes the description from the actual base/head, current diff, human decisions, and scoped verification evidence. Early descriptions are drafts. Dismissed reminders remain suppressed under their recorded conditions; suppression neither authorizes an action nor closes it.

## Commits

Dstack explicitly applies Addy's [git-workflow-and-versioning](vendor/addy-agent-skills/skills/git-workflow-and-versioning/SKILL.md) before preparing or making commits, including build's per-task commits. The shared [commit policy](skills/dstack/dstack-operator/references/composition.md#commits) requires Conventional Commits (`type(optional-scope): description`), scoped staging, and reporting the resulting commit and verification. Project-specific requirements and your assignment take precedence. “Do not commit” remains effective; a message-only request does not create a commit.

This is skill guidance applied by the agent, not an installed Git hook. Raw upstream invocations bypass dstack's composition policy.

## Context and continuing work

Operator-driven execution maintains one task record, defaulting to `.tasks/<task-id>/task.md` in the task worktree. It links the brief, specification, plan, assignments, results, workspace, decisions, and continuation context. The operator establishes the canonical directory and creates/reuses the record before the first task artifact write, updates it at meaningful checkpoints, and returns its path with the next action. On resume, it reconciles the record with Git and evidence. Advice-only requests remain read-only.

The [task-record contract](skills/dstack/dstack-operator/references/task-record.md) documents the template, guarded update helper, parent-writer ownership, and preservation before worktree cleanup. The record is resumable context; it does not prove completion or grant authorization. New task artifacts default to `.tasks/<task-id>/`; explicit project locations and existing records can be reused without relocation. The template includes workspace observations, toolkit revision, reminder preferences, and owned resources. Create only the files needed for the task; `.tasks` is not automatically ignored or committed, and retention follows project policy.

Use Addy's [context-engineering skill](vendor/addy-agent-skills/skills/context-engineering/SKILL.md) for project instructions, relevant context selection, context budgeting, and handoffs. The task record indexes this context without duplicating detailed artifacts.

At the start of unfamiliar work:

```text
/skill:context-engineering Review the existing project instructions and .tasks/ENG-123/spec.md. Identify the commands, conventions, source files, and missing context relevant to this change. Report gaps without editing project guidance.
```

To continue with an existing child, inspect its run ID and use pi-subagents' steer or retained resume actions as appropriate. See [delegation](#subagents-pi-subagents).

When moving to a fresh session, use the skill's [restartable session boundary guidance](vendor/addy-agent-skills/skills/context-engineering/SKILL.md#restartable-session-boundaries):

```text
/skill:context-engineering Prepare the CSV export work for continuation in a fresh session. Record the restart information defined by the skill in the existing task documents. Distinguish completed, unfinished, and unverified work. Do not implement further changes or commit.
```

Then, in the fresh Pi session opened in the same worktree:

```text
/skill:context-engineering Resume context from .tasks/ENG-123/spec.md and .tasks/ENG-123/plan.md. Read the recorded continuation information, reconcile it with actual files and Git state, and report the next task and verification gaps. Stop for my assignment.
```

Use the canonical task record and existing linked artifacts rather than creating duplicate handoff documents. Preserve task evidence independently of backend retention. Addy defines handoff context; pi-subagents manages child execution and retained-run eligibility.

## Linear and external context

The packaged [linear-context skill](skills/linear-context/SKILL.md) reads issues through the official Linear MCP server using Pi's native MCP support. Configure the connection and OAuth sign-in using [Linear MCP setup](SETUP.md#linear-mcp-setup). A separately configured tool or CLI is also supported. The operator discovers the integration skill and consumes its results; dstack contains no Linear-specific routing or API implementation.

```text
/operator Use the Linear context skill to retrieve ENG-123 and ENG-124. Assess scope and dependencies, then prepare a specification assignment. Stop for review.
/skill:linear-context Retrieve ENG-123 with relevant requirements, decisions, and dependencies. Return source-linked context without updating Linear.
```

Issue IDs and URLs require an authenticated integration available to Pi. Without one, provide an exported issue file as the brief. The parent captures context once for swarm/arena and passes the same inputs to workers. Retrieving an issue does not authorize status updates, comments, or implementation; the current assignment determines the next action.

## Commands and upstream skills

Use `/operator <brief|assignment|question>` to start or continue work, or choose `/sdlc spec`, `/sdlc plan`, `/sdlc build`, or `/sdlc review` for a specific assignment. `/swarm` and `/arena` select the SDLC parallel-work skills. `/sdlc` shows help; `/sdlc agents` checks subagent availability.

Use `/skill:review-design` to review an assigned specification, implementation plan, or both. Use `/sdlc review` to review implementation changes and their verification evidence. [Design review skill](skills/review-design/SKILL.md)

Addy's skills are available through Pi's native `/skill:<name>` commands, for example `/skill:debugging-and-error-recovery`. Four pstack skills are also available directly: `/skill:architect`, `/skill:blast-radius`, `/skill:how`, and `/skill:why`. The rest of pstack is vendored as reference material; its original swarm and arena are deferred. Dstack can read relevant upstream methods internally without requiring you to invoke them.

`/sdlc skills [query]` lists bundled methods and their availability. Pi's normal skill commands apply a single upstream skill directly; they do not automatically apply dstack's composition or commit policy. Some upstream methods assume Cursor-specific capabilities; the shared [Pi compatibility note](extensions/pi-compatibility.md) explains the mapping.

## Swarm and arena

The SDLC [swarm](skills/swarm/SKILL.md) and [arena](skills/arena/SKILL.md) skills implement parallel execution methods for Pi and pi-subagents. [pstack's swarm](https://github.com/cursor/plugins/tree/main/pstack/skills/swarm) and [arena](https://github.com/cursor/plugins/tree/main/pstack/skills/arena) are prior art/reference work. The SDLC commands use the local implementations and pi-subagents backend.

**Swarm** assigns complementary work, reconciles outputs, and verifies the integrated result:

```text
/swarm Implement CSV export from .tasks/ENG-123/plan.md. Split independent parser and endpoint work against the agreed interface. Give writers separate worktrees, integrate into a dedicated worktree, run the acceptance checks, and report remaining issues. Do not commit or merge to my branch.
```

It also supports parallel investigations and reviews. Workers get standalone briefs and explicit ownership; failures and missing slices remain visible. File-only review can share a stable checkout. Code changes and executable probes use isolated worktrees and separately owned runtime resources where needed.

**Arena** develops competing solutions and synthesizes one result:

```text
/arena Implement .tasks/ENG-123/spec.md with two independent candidates from the same baseline. Compare correctness, cancellation, memory use, and maintainability. Judge the actual changes, integrate the selected base plus justified improvements, and verify the final implementation. Do not commit or merge to my branch.
```

For design work, ask for competing design documents and a recommendation instead. Criteria are established before candidates run. Independent judging is evidence to assess; it is not a vote that overrides failed acceptance checks. Additional model providers are optional, not required.

Both skills use the native pi-subagents tool, run IDs, and control actions. The parent coordinates the engineering work; no custom agent runner or workflow controller is introduced. The [shared workspace helper](skills/swarm/references/workspaces.md) creates branches/worktrees from one baseline and captures complete patches, including new files. It supports an explicit snapshot of uncommitted source work, preserves the source checkout/index, and never chooses winners, integrates patches, or removes worktrees.

Run `/swarm` or `/arena` without arguments for help, or `/skill:swarm` and `/skill:arena` to invoke the skills directly. `/sdlc swarm` and `/sdlc arena` remain available if direct command names collide. Preserve needed results before stopping children; retain worktrees until their changes are accepted or discarded. Authorize commits, merges, and external publication separately when those are wanted.

## Subagents: pi-subagents

Install the backend using [subagent setup](SETUP.md#subagent-setup). The reviewed release is 0.90.0; use `/subagents-guide` for the installed API. Pi owns package loading, and pi-subagents owns child execution, retained continuation, nesting, supervisor messages, and fleet visibility. SDLC provides no replacement runner.

### Manual delegation without a parent model call

Use pi-subagents' native `/run` command with a packaged stage profile:

```text
/run dstack-spec Read briefs/export.md. Draft .tasks/ENG-123/spec.md and stop for scope review.
/run dstack-plan Use .tasks/ENG-123/spec.md. Write .tasks/ENG-123/plan.md and stop for review.
/run dstack-build Implement P-001 from .tasks/ENG-123/plan.md. Do not commit; return verification evidence.
/run dstack-review Review the current diff against .tasks/ENG-123/spec.md. Do not repair source.
```

The command launches the child directly. Each profile defaults to fresh context and declares its own skill list. The spec and plan profiles can edit artifacts, the build profile can also run shell commands for verification, and the review profile has file inspection tools.

SDLC and pi-subagents must both be loaded. Run Pi from the intended task worktree; `/run` uses the session workspace. Reference brief or assignment files instead of pasting long inputs. Give the task its authority and stopping point. Agent profiles still control capabilities: the dstack reviewer cannot execute shell-based checks and must report that evidence gap for the parent to resolve.

For background execution and a persisted result, append `--bg` and optionally bind `output`:

```text
/run dstack-build[output=.tasks/ENG-123/results/P-001.md] Execute .tasks/ENG-123/assignments/P-001.md. Do not commit. --bg
```

Use `/subagents-fleet` to inspect and control the run. Preserve the report and reconcile the result with the task record before progression. Do not launch concurrent writers in the same worktree. See [profile skills](#profile-skills) for context selection and skill inheritance.

Review results identify their base/head or artifact scope, relevant dirty working state, reviewer/session and model when known, self-review versus a separate fresh-session reviewer, tool capabilities, and executed/unavailable checks. Changing models in the implementing session remains self-review; a different model is optional diversity.

Direct `/sdlc plan <specification|assignment>` runs in the current session. `/run dstack-plan <assignment>` launches a child. The operator is not required for manual delegation. The stage profiles are leaves; delegating swarm/arena as a whole requires a coordinator profile with nesting permission.

### Profile skills

Each packaged dstack profile sets `defaultContext: fresh` and `inheritSkills: false`. A fresh child sees the names and descriptions in its profile's `skills` list and reads the full instructions as needed. The list controls which skills appear in the child prompt. The child can still read files within the access granted by its tools, including references linked by a selected skill.

| Profile | Default skill coverage |
| --- | --- |
| [`dstack-spec`](agents/pi-subagents/dstack/spec/agent.md) | Specification, requirements discovery, and domain modeling |
| [`dstack-plan`](agents/pi-subagents/dstack/plan/agent.md) | Task breakdown, software architecture, and decision records |
| [`dstack-build`](agents/pi-subagents/dstack/build/agent.md) | Incremental implementation, TDD, verification, debugging, performance measurement, and the full Go skill set |
| [`dstack-review`](agents/pi-subagents/dstack/review/agent.md) | Code quality, critical review, performance evidence, and the full Go skill set |

Build and review both include `coding-go-code-quality`, `coding-go-comments`, `coding-go-concurrency`, `coding-go-naming-conventions`, `coding-go-stretchr-testify`, and `coding-go-testing`. The child can load them as relevant to the assignment. Testify guidance applies when the project already uses Testify.

Both profiles also include [performance measurement](skills/performance-measurement/SKILL.md). Build can run a comparison within its assignment. The read-only reviewer assesses the recorded evidence. The Plan, Build, and Review stage skills link to pstack's idempotency and shared-state principles for work involving retries, restarts, or concurrent writes.

**Customize a project or personal setup.** Merge a `skills` override into `subagents.agentOverrides` in the project's `.pi/settings.json` or in `~/.pi/agent/settings.json`. A project override for `skills` takes precedence over the user override for that field. The override replaces the entire profile list, so copy the full list from the linked profile if you want to extend it. Keep the matching `dstack-*` skill for the packaged stage prompt, which tells the child to follow that method. This example narrows a project's reviewer to code quality and performance comparisons.

```json
{
  "subagents": {
    "agentOverrides": {
      "dstack-review": {
        "skills": ["dstack-review", "code-review-and-quality", "performance-measurement"]
      }
    }
  }
}
```

Use the `name` from a skill's `SKILL.md`. Pi-subagents resolves names using the profile's `skillPath` entries and then its normal skill discovery. `/sdlc skills [query]` can help find bundled names. To restore the packaged list, remove the `skills` override from the applicable settings scopes.

**Change a shipped default.** In the dstack checkout, edit the corresponding `agent.md` linked above. Add or remove names under `skills`. Keep `skillPath` aligned with the bundled defaults so the profile resolves those exact `SKILL.md` files from any task worktree. Paths are relative to `agent.md`, and adding a path only makes it a candidate for selection. Restart Pi and start a new child to verify the updated selection.

**Keep the child fresh.** Omit `--fork` from `/run` and leave the backend's `defaultSubagentContext` unset or set to `fresh`. A backend default of `fork` can override the profile default. For tool launches, pass `options: {context: "fresh"}` explicitly. A fork carries the parent's prompt and skill catalog even when the profile sets `inheritSkills: false`.

### Model selection

Set per-stage models using pi-subagents' native `subagents.agentOverrides` in `~/.pi/agent/settings.json` or a project's `.pi/settings.json`. Project settings take precedence for fields set in both files. Replace the example values with model IDs from your Pi configuration.

```json
{
  "subagents": {
    "agentOverrides": {
      "dstack-spec": { "model": "<provider>/<spec-model>" },
      "dstack-plan": { "model": "<provider>/<plan-model>" },
      "dstack-build": { "model": "<provider>/<build-model>" },
      "dstack-review": { "model": "<provider>/<review-model>" }
    }
  }
}
```

The profiles leave the model unset. Pi-subagents can use `subagents.defaultModel` for stages without an override, then fall back to the parent model. An explicit model for a single launch takes precedence. When switching models, check [reasoning-effort compatibility](extensions/pi-compatibility.md#model-and-reasoning-effort) before dispatch.

### Agent-selected delegation

For delegation selected by the current agent, ask Pi naturally:

```text
Use a reviewer subagent to review the current diff against .tasks/ENG-123/spec.md. Read the dstack review method and use its full composition. Return findings and evidence gaps without repairing source.
```

A native tool launch resembles:

```js
subagent({
  agent: "dstack-review",
  task: "Review the assigned diff against /absolute/project/.tasks/ENG-123/spec.md. Do not repair source.",
  cwd: "/absolute/project",
  async: true,
  output: "/absolute/reports/export-review.md",
  options: {context: "fresh"}
})
```

If only `subagents_enable` is available, activate it first. Inspect profiles and the tool schema rather than assuming all roles inherit skills or extension tools. Give children explicit artifact/method paths, scope, permissions, and stopping points. For running children use `status` and `steer`; for eligible retained children use `resume`. Inspect `/subagents-fleet` for live runs and supervisor questions. Preserve needed results in task artifacts regardless of backend retention.

Independent writers need separate assigned worktrees. SDLC swarm/arena already prepare those workspaces; pass them as cwd rather than creating a second backend-managed worktree. Runtime completion does not prove acceptance.

Nested fanout is supported for explicitly authorized coordinator profiles and constrained by inherited depth/capability limits. The default two-level nesting is sufficient for operator → coordinator → workers. Ordinary workers remain leaves unless deliberately configured otherwise.

### Delegating SDLC methods

Direct `/sdlc spec`, `plan`, `build`, and `review` still apply their methods in the current session. The operator can delegate an assigned method by giving a child the same wrapper path, inputs, workspace, authority, and stopping point; no separate worker methodology is required. The operator uses the corresponding stage profile when it delegates a method.

A proposed execution policy is to keep intake, worktree lifecycle, task records, human decisions, and final acceptance assessment in the operator; use fresh children for substantial method assignments and independent review. Swarm/arena need a coordinator profile with nesting authority if delegated as a whole. Configure capabilities through pi-subagents profiles, not by rewriting the SDLC methods. The parent remains the task-record writer; child results are reconciled before progression.

## What takes precedence

The user assignment and project instructions govern scope and permissions. Dstack composes Addy's default methods with relevant pstack analysis; packaged helpers cover worktree inspection, project verification, CI diagnostics, and performance measurement. Upstream prose does not independently authorize installs, commits, external writes, or extra work. Existing approval remains applicable; do not repeatedly ask for it.

Child lifecycle is execution support; it does not select engineering stages or advance tasks. There is no stage machine, automatic progression, task scheduler, or workflow service. Tool allowlists restrict child capabilities; this is not an OS sandbox. Writable workers can affect files outside cwd through shell commands. Use trusted assignments and project isolation appropriate to the work.
