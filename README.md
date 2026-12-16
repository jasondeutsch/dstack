# dstack

**Agentic Engineering Toolkit**

Dstack provides a shared software engineering workflow for coding agents. It combines specification, planning, implementation, review, and verification with task context, workspace isolation, and human decision checkpoints.

Use a single engineering method, work through an assignment with an operator, or delegate bounded work to separate agents. Engineering skills, task records, and verification practices are shared across harness integrations.

## Get started

| Integration | Guide |
| --- | --- |
| Pi | [Setup and usage](pi/README.md) |
| Claude Code | [Setup, capabilities, and rollout](claude/README.md) |

See [setup](setup.md) for installation entry points. Each integration guide describes its commands, configuration, and supported execution modes.

## Engineering workflow

| Method | Outcome |
| --- | --- |
| [Operator](skills/dstack/dstack-operator/SKILL.md) | Assess the assignment, coordinate workspaces and artifacts, and identify the next authorized stage. |
| [Specification](skills/dstack/dstack-spec/SKILL.md) | Define behavior, constraints, and acceptance criteria for scope review. |
| [Planning](skills/dstack/dstack-plan/SKILL.md) | Turn accepted scope into a design and ordered, verifiable tasks. |
| [Build](skills/dstack/dstack-build/SKILL.md) | Implement and verify the assigned work. |
| [Review](skills/dstack/dstack-review/SKILL.md) | Evaluate the candidate against requirements, engineering quality, and verification evidence. |

Use the stages appropriate to the assignment's scope and risk. The operator delegates engineering stages and requires human approval at defined transitions by default. Authorized implementation includes a build–review cycle; when human-in-loop is disabled, remediation is bounded and adjudicated by the operator. Both behaviors can be configured per invocation. Reconcile existing decisions and return control at the applicable checkpoint. See the [shared operator approval policy](skills/dstack/dstack-operator/references/composition.md#controller-approval-options).

Build and review load language-specific guidance on demand, starting with [Go implementation](skills/dstack/dstack-build/references/go.md) and [Go review](skills/dstack/dstack-review/references/go.md).

The [composition policy](skills/dstack/dstack-operator/references/composition.md) defines how the methods reuse Addy Osmani's engineering skills, pstack techniques, and dstack's specialist skills.

## Shared work contracts

An assignment can be inline or in a Markdown file. Include an outcome, relevant inputs, a workspace, permitted actions, verification, and a stopping point. A brief defines the objective, the specification defines behavior and acceptance, the plan breaks delivery into tasks, and the result records changes, verification evidence, and open issues. See the [work contract and assignment template](skills/dstack/dstack-operator/references/work-contracts.md).

### Execution methods

![Execution methods. Build handles one scoped implementation, Swarm divides complementary work and integrates the results, and Arena compares alternatives against common criteria.](docs/images/execution-methods.png)

**Build** executes a bounded implementation. **Swarm** divides complementary work among agents. **Arena** uses competing candidates for consequential choices. The parent reconciles results and evaluates the integrated or selected outcome against acceptance criteria.

[Swarm](skills/swarm/SKILL.md) · [Arena](skills/arena/SKILL.md) · [Shared workspace helper](skills/swarm/references/workspaces.md)

### Workspace and task continuity

Use one task manifest, normally `.tasks/<task-id>/task.md`, to record the objective, workspace, decision history, current assignment, and candidate evidence. New default IDs combine a sortable UTC timestamp, a sequence, and the feature slug. Reconcile recorded Git state with the worktree before resuming. See the [task-record contract](skills/dstack/dstack-operator/references/task-record.md).

Give concurrent writers separate worktrees. Read-only review may share a stable checkout. Isolate mutable runtime resources when required. Preserve unrelated work, and give delegated agents explicit workspace ownership and stopping points.

[Task record](skills/dstack/dstack-operator/references/task-record.md) · [Workspace lifecycle](skills/dstack/dstack-operator/references/task-operations.md)

### Verification and delivery

Use project-owned checks and retain evidence for the exact candidate. Dstack includes [project verification](skills/project-verification/SKILL.md), [structural search](skills/structural-search/SKILL.md), and [Go ast-grep rules](rules/go/README.md). Review can assess recorded checks and gaps or run permitted independent verification.

The [commit policy](skills/dstack/dstack-operator/references/composition.md#commits) uses scoped staging, Conventional Commits, and verification before a commit. Assignment and project instructions govern authorization for commits, merges, pushes, and external updates.

## Related capabilities

- [Skills and evaluation](skills/README.md) — local methods, specialist guidance, and skill evaluations.
- [Prompt templates](prompts/README.md) — reusable response and task instructions.
- [MLflow](observability/mlflow/) — shared tracing server for agent sessions, tool usage, and delegation.
- [Linear automation](linear/README.md) — issue intake, delivery coordination, and publication requirements.

## Repository layout

| Path | Contents |
| --- | --- |
| [`skills/`](skills/) and [`vendor/`](vendor/) | Canonical local skills and reviewed upstream sources |
| [`prompts/`](prompts/) | Reusable prompt content |
| [`rules/`](rules/) | Structural analysis rules |
| [`operator/`](operator/) | Shared stage selection, task routing, and checkpoints |
| [`config/`](config/) | Shared source catalog |
| [`pi/`](pi/) and [`claude/`](claude/) | Harness-specific integrations, profiles, and documentation |
| [`observability/`](observability/) and [`linear/`](linear/) | Observability and issue-driven delivery components |
| [`docs/`](docs/) and [`scripts/`](scripts/) | Project guidance, source maintenance, and repository utilities |

[License notices](LICENSE) · [Upstream review and maintenance](docs/upstream.md) · [Repository utilities](scripts/README.md)
