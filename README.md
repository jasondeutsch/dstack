# dstack

**Agentic Engineering Workshop for Pi**

Dstack brings specification, planning, implementation, and review into a Pi session. Use one method directly, work through an assignment with the operator, or delegate to fresh subagents with role-specific skills. The operator keeps track of the workspace and evidence while you decide when work is ready to proceed.

[Install Pi extensions](setup.md#install-the-pi-extensions) · [Full architecture diagram](docs/images/arch.png) · [Sources and maintenance](docs/upstream.md) · [Repository utilities](scripts/README.md)

## Commands and upstream skills

| Command | Use it to |
| --- | --- |
| `/operator <brief or question>` | Enter operator mode for one assignment. Start with read-only intake and run one authorized stage. |
| `/operator --stage <stage> <assignment>` | Explicitly select spec, plan, build, review, or operations. |
| `/sdlc spec <brief>` | Define behavior, constraints, and acceptance criteria for review. |
| `/sdlc plan <specification>` | Turn the specification into ordered, verifiable tasks. |
| `/sdlc build <assignment>` | Implement and verify one task. Explicitly request `auto` for an approved whole-plan assignment. |
| `/sdlc review <scope>` | Review implementation changes and evidence. Use `/skill:review-design` to review a specification or plan. |
| `/sdlc skills [query]` | Search bundled skills. For Go guidance, try `/sdlc skills coding-go-`. |
| `/sdlc agents` | Check whether the subagent interface is registered. |

```text
/operator Prepare a task worktree for CSV export, draft a specification, and stop for scope review.
/operator continue ENG-123 -- Implement the next approved task and return after verification.
/operator --stage plan Draft a plan from the accepted CSV export spec at .tasks/ENG-123/spec.md.
/sdlc plan Use .tasks/ENG-123/spec.md to draft a plan with verification steps and stop for review.
/sdlc build Implement P-001 from .tasks/ENG-123/plan.md. Verify it and return evidence. Do not commit.
/sdlc review Review the current diff against the specification and report findings without editing source.
```

The [dstack stage skills](skills/dstack/) apply Addy Osmani’s command compositions and bring in pstack methods for architecture, impact analysis, and design rationale as needed. Pi also supports direct invocation, for example `/skill:coding-go-comments`, `/skill:debugging-and-error-recovery`, or `/skill:blast-radius`. See the [composition policy](skills/dstack/dstack-operator/references/composition.md) and [Pi compatibility notes](pi/compatibility.md).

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

For a natural-language assignment, Pi starts an operator run with read-only file and Git tools. The agent assesses intent, scope, and existing decisions. The extension maps that assessment to one stage and loads its skill with a stopping point. A readiness question or a pending decision ends at intake. With `--stage`, the user selects the stage and supplies its assignment directly. The tool restrictions for intake and review apply to model tool calls. During execution, the stage skill governs allowed changes within the assignment.

Use `/operator continue <task-id>` from the task worktree or supply a Markdown record path in place of the ID. Append ` -- <instructions>` to state the next authorized assignment.

Operator-driven work uses one task record, normally `.tasks/<task-id>/task.md`. It links the brief, spec, plan, assignments, results, and decisions to the workspace. Start a new Pi session in that worktree, point the operator at the existing record, and name the next approved task. The operator checks the record against Git and the available evidence before continuing. See the [task-record contract](skills/dstack/dstack-operator/references/task-record.md) and [restartable session guidance](vendor/addy-agent-skills/skills/context-engineering/SKILL.md#restartable-session-boundaries).

With [Linear configured](setup.md#linear-mcp-setup), `/skill:linear-context` can retrieve a brief and related decisions through Pi’s MCP support. The parent can pass source-linked context to workers after retrieving it once.

### Commits

The [commit policy](skills/dstack/dstack-operator/references/composition.md#commits) uses scoped staging, Conventional Commits, and verification before a commit. The assignment and project instructions govern authorization for commits, merges, pushes, and external updates.

## Subagents: pi-subagents

Pi-subagents is the delegation backend. It owns child launches, run IDs, steering, and retained continuation. Dstack supplies the profiles and engineering methods. Use `/subagents-guide` for the installed API and `/subagents-fleet` to inspect runs.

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
| [`dstack-spec`](pi/profiles/spec/agent.md) | Requirements discovery, specification, domain modeling | File inspection and editing |
| [`dstack-plan`](pi/profiles/plan/agent.md) | Task breakdown, architecture, decision records | File inspection and editing |
| [`dstack-build`](pi/profiles/build/agent.md) | Implementation, debugging, verification, Go, performance measurement | File inspection, editing, and shell |
| [`dstack-review`](pi/profiles/review/agent.md) | Code quality, Go, and performance evidence | File inspection |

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

**Choose a model.** Set `model` under the same per-agent override, or use `subagents.defaultModel` for a shared default. The shipped profiles leave model selection to pi-subagents and the parent session. See [reasoning-effort compatibility](pi/compatibility.md#model-and-reasoning-effort).

## Pi Observe

![Pi Observe data flow. The Pi extension captures events into local JSONL journals. The Rust reader indexes the journals in SQLite and serves a terminal view and offline reports.](docs/images/pi-observe.png)

Pi Observe is an optional companion for Pi. The capture extension and Rust reader install independently and share a private journal directory at `~/.pi-observe`. Use `pi-observe live` to switch between sessions, compare context use, and inspect tool failures. The inspector can read available call details from Pi’s saved transcript on demand. See the [Pi Observe quick start](observability/pi-observe/README.md#quick-start) and [journal format](observability/pi-observe/README.md#journal-format-and-operations).

For browser-based trace inspection, [local MLflow](observability/mlflow/README.md) runs as a standalone Docker service. The installed tracing extension sends traces to the local server by default.

## Repository layout

| Path | Contents |
| --- | --- |
| [`pi/`](pi/) | Pi extension installer, SDLC extension, pi-subagents profiles, runtime settings, and execution guidance |
| [`skills/`](skills/) and [`vendor/`](vendor/) | Local skills and reviewed upstream sources |
| [`prompts/`](prompts/) | Reusable prompt templates |
| [`config/sources.json`](config/sources.json) | Shared catalog of toolkit sources |
| [`observability/`](observability/) | Independently installed Pi Observe and MLflow |
| [`docs/`](docs/) and [`scripts/`](scripts/) | Setup, diagrams, project guidance, and repository utilities |
| [`package.json`](package.json) | Root Pi package manifest |

[License notices](LICENSE) · [Upstream review and maintenance](docs/upstream.md)
