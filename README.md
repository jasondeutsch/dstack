# dstack

**Agentic Engineering Workshop for Pi**

Dstack brings specification, planning, implementation, and review into a Pi session. Use one method directly, work through an assignment with the operator, or delegate to fresh subagents with role-specific skills. The operator keeps track of the workspace and evidence while you decide when work is ready to proceed.

[Setup](SETUP.md) · [Full architecture diagram](arch.png) · [Sources and maintenance](upstream.md) · [Repository utilities](scripts/README.md)

## Quick start

Start from the project or Git worktree you want Pi to use. With dstack checked out locally and Pi 1.7.0+ configured, load the package for one session.

```sh
cd /absolute/path/to/project
pi -e /absolute/path/to/dstack
```

In Pi, run `/sdlc` to see the available commands. Give `/operator` a brief when you want help deciding how to proceed, or choose a stage when you already know the assignment.

```text
/operator Prepare a task worktree for CSV export, draft a specification, and stop for scope review.
/sdlc plan Use .tasks/ENG-123/spec.md to draft a plan with verification steps and stop for review.
/sdlc build Implement P-001 from .tasks/ENG-123/plan.md. Verify it and return evidence. Do not commit.
/sdlc review Review the current diff against the specification and report findings without editing source.
```

For persistent setup, preview the configuration changes from your project directory, then run the same command without `--dry-run` to apply them.

```sh
python3 /absolute/path/to/dstack/scripts/setup-pi.py --dry-run
```

The script adds dstack to your existing Pi settings. Use `--scope project` to configure only the current project. Add `--with-subagents` for delegation or `--with-linear` to configure the read-only Linear endpoint. [Setup details](SETUP.md#configure-an-existing-pi-installation) · [Prompt templates](prompts/README.md)

## Commands and upstream skills

| Command | Use it to |
| --- | --- |
| `/operator <brief or question>` | Inspect current work, establish scope and workspace, choose a method, or resume a task. |
| `/sdlc spec <brief>` | Define behavior, constraints, and acceptance criteria for review. |
| `/sdlc plan <specification>` | Turn the specification into ordered, verifiable tasks. |
| `/sdlc build <assignment>` | Implement and verify one task. Explicitly request `auto` for an approved whole-plan assignment. |
| `/sdlc review <scope>` | Review implementation changes and evidence. Use `/skill:review-design` to review a specification or plan. |
| `/sdlc skills [query]` | Search bundled skills. For Go guidance, try `/sdlc skills coding-go-`. |
| `/sdlc agents` | Check whether the subagent interface is registered. |

The [dstack stage skills](skills/dstack/) apply Addy Osmani’s command compositions and bring in pstack methods for architecture, impact analysis, and design rationale as needed. Pi also supports direct invocation, for example `/skill:coding-go-comments`, `/skill:debugging-and-error-recovery`, or `/skill:blast-radius`. See the [composition policy](skills/dstack/dstack-operator/references/composition.md) and [Pi compatibility notes](extensions/pi-compatibility.md).

Use [SkillEvaluator](skills/README.md#skill-evaluations) to check how a skill affects Pi’s output in paired trials.

## Shared work contracts

An assignment can be inline or in a Markdown file. Give it an outcome, relevant inputs, a workspace, permitted actions, verification, and a stopping point. A brief defines the objective, the specification defines behavior and acceptance, and the plan breaks delivery into tasks. A result records changes, verification evidence, and open issues. Use the artifacts the assignment needs. See the [work contract and assignment template](skills/dstack/dstack-operator/references/work-contracts.md).

### Swarm and arena

![Execution methods. Build handles one scoped implementation, Swarm divides complementary work and integrates the results, and Arena compares alternatives against common criteria.](docs/images/execution-methods.png)

Choose one execution method for the assignment. **Swarm** works well when independent contributors can own distinct parts, such as a parser and an endpoint. **Arena** gives multiple candidates the same brief when the design choice benefits from comparison. The parent reconciles results and checks the integrated or selected outcome against the acceptance criteria. See the [swarm skill](skills/swarm/SKILL.md), [arena skill](skills/arena/SKILL.md), and [shared workspace helper](skills/swarm/references/workspaces.md).

### Task worktree lifecycle

The operator records the base revision, workspace path, Git state, and ownership. Run Pi from the intended worktree, or pass the child an explicit working directory. Creating a worktree leaves the current Pi session in its original directory.

Give concurrent writers separate worktrees. File-only review can share a stable checkout. Worktrees isolate checkout changes, while services, ports, and databases need their own runtime isolation. The operator preserves dirty work and reconciles results before authorized integration or cleanup. See the [task workspace guide](skills/dstack/dstack-operator/references/task-operations.md).

### Context and continuing work

Operator-driven work uses one task record, normally `.tasks/<task-id>/task.md`. It links the brief, spec, plan, assignments, results, and decisions to the workspace. Start a new Pi session in that worktree, point the operator at the existing record, and name the next approved task. The operator checks the record against Git and the available evidence before continuing. See the [task-record contract](skills/dstack/dstack-operator/references/task-record.md) and [restartable session guidance](vendor/addy-agent-skills/skills/context-engineering/SKILL.md#restartable-session-boundaries).

With [Linear configured](SETUP.md#linear-mcp-setup), `/skill:linear-context` can retrieve a brief and related decisions through Pi’s MCP support. The parent can pass source-linked context to workers after retrieving it once.

### Commits

The [commit policy](skills/dstack/dstack-operator/references/composition.md#commits) uses scoped staging, Conventional Commits, and verification before a commit. The assignment and project instructions govern authorization for commits, merges, pushes, and external updates.

## Subagents: pi-subagents

Pi-subagents 0.90.0 is the reviewed backend. It owns child launches, run IDs, steering, and retained continuation. Dstack supplies the profiles and engineering methods. Use `/subagents-guide` for the installed API and `/subagents-fleet` to inspect runs.

![Delegation flow. The parent sends a scoped assignment and working directory. A fresh Pi child reads its profile-selected skills and returns artifacts and verification evidence to the parent.](docs/images/fresh-subagents.png)

### Manual delegation without a parent model call

Use `/run` with both packages loaded. The command uses the current Pi workspace.

```text
/run dstack-review Review the diff against .tasks/ENG-123/spec.md. Return findings and evidence gaps.
/run dstack-build[output=.tasks/ENG-123/results/P-001.md] Execute .tasks/ENG-123/assignments/P-001.md. Do not commit. --bg
```

For agent-selected delegation, ask the operator for a named profile and give it the same assignment details. A direct tool launch can specify `cwd` and `options: {context: "fresh"}`. If the session only exposes `subagents_enable`, activate it first. Use run IDs to steer live children or resume eligible retained runs. Preserve needed results in task artifacts. The packaged stages are leaf roles. Further delegation requires an authorized coordinator profile.

### Profile skills

The packaged profiles use `defaultContext: fresh` and `inheritSkills: false`. A fresh child sees its selected skill names and descriptions and reads the instructions as needed. Launching with `--fork` carries the parent prompt and skill catalog. Keep the backend’s `defaultSubagentContext` unset or set to `fresh` for profile-scoped launches.

| Profile | Default coverage | Tool access |
| --- | --- | --- |
| [`dstack-spec`](agents/pi-subagents/dstack/spec/agent.md) | Requirements discovery, specification, domain modeling | File inspection and editing |
| [`dstack-plan`](agents/pi-subagents/dstack/plan/agent.md) | Task breakdown, architecture, decision records | File inspection and editing |
| [`dstack-build`](agents/pi-subagents/dstack/build/agent.md) | Implementation, debugging, verification, Go, performance measurement | File inspection, editing, and shell |
| [`dstack-review`](agents/pi-subagents/dstack/review/agent.md) | Code quality, Go, and performance evidence | File inspection |

Build and Review include all six Go skills covering code quality, comments, concurrency, naming, Testify, and testing. Build can run a benchmark within its assignment. Review assesses the recorded evidence. See the [performance measurement skill](skills/performance-measurement/SKILL.md).

**Customize a project or personal profile.** Merge `subagents.agentOverrides` into the project’s `.pi/settings.json` or `~/.pi/agent/settings.json`. Project settings take precedence for fields set in both places. The `skills` override replaces the entire list. Copy the full list to extend it and keep the matching `dstack-*` entry for the stage method. This example narrows the reviewer to code quality and performance comparisons.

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

**Change a shipped profile.** Edit the linked `agent.md`. Use names from `SKILL.md` frontmatter under `skills`. Keep bundled file paths under `skillPath` relative to the profile. Pi-subagents checks those paths before normal skill discovery. Restart Pi and launch a fresh child to verify the new selection. To restore the shipped defaults after a settings override, remove that override.

**Choose a model.** Set `model` under the same per-agent override, or use `subagents.defaultModel` for a shared default. The shipped profiles leave model selection to pi-subagents and the parent session. See [reasoning-effort compatibility](extensions/pi-compatibility.md#model-and-reasoning-effort).

## Pi Observe

![Pi Observe data flow. The Pi extension captures events into local JSONL journals. The Rust reader indexes the journals in SQLite and serves a terminal view and offline reports.](docs/images/pi-observe.png)

Pi Observe is an optional companion for Pi. The capture extension and Rust reader install independently and share a private journal directory at `~/.pi-observe`. Use `pi-observe live` to switch between sessions, compare context use, and inspect tool failures. The inspector can read available call details from Pi’s saved transcript on demand. See the [Pi Observe quick start](pi-observe/README.md#quick-start) and [journal format](pi-observe/README.md#journal-format-and-operations).

For browser-based trace inspection, [local MLflow](mlflow/README.md) runs as a standalone Docker service. Pi can send traces to it through an opt-in extension.

## Repository layout

| Path | Contents |
| --- | --- |
| [`extensions/`](extensions/) | Pi commands and execution compatibility |
| [`agents/`](agents/) | Packaged pi-subagents profiles |
| [`skills/`](skills/) and [`vendor/`](vendor/) | Local skills and reviewed upstream sources |
| [`pi-observe/`](pi-observe/) | Independent Pi extension and Rust CLI |
| [`mlflow/`](mlflow/) | Standalone local MLflow service and opt-in Pi tracing |
| [`configs/pi/`](configs/pi/), [`templates/`](templates/), and [`scripts/`](scripts/) | Configuration examples, project guidance, and repository utilities |
| [`config.json`](config.json) and [`package.json`](package.json) | Command mappings, source records, and Pi package manifest |

[License notices](LICENSE) · [Upstream review and maintenance](upstream.md)
