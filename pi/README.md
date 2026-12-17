# Dstack for Pi

Pi provides the SDLC extension, controller-managed operator workflow, profile-based delegation, and MLflow tracing.

[Setup](setup.md) · [Pi architecture diagram](../docs/images/arch.png) · [Shared workflow](../README.md) · [Execution compatibility](compatibility.md)

## Commands and upstream skills

| Command | Use it to |
| --- | --- |
| `/operator <brief or question>` | Enter operator mode for one assignment. Start with read-only intake and delegate the authorized stage or bounded build–review cycle. |
| `/operator --stage <stage> <assignment>` | Explicitly select spec, plan, build, review, or operations. |
| `/operator --subagent=false <assignment>` | Execute in the parent session instead of delegating. `--inline` is an alias. |
| `/operator --approve-mode=auto <assignment>` | Remove additional human approval checkpoints for this invocation; preserve task authority and evidence requirements. |
| `/operator --cancel` | Request cancellation of the active delegated stage; wait for its terminal result before retrying. |
| `/sdlc spec <brief>` | Define behavior, constraints, and acceptance criteria for review. |
| `/sdlc plan <specification>` | Turn the specification into ordered, verifiable tasks. |
| `/sdlc build <assignment>` | Implement and verify one task. Explicitly request `auto` for an approved whole-plan assignment. |
| `/sdlc review <scope>` | Review implementation changes and evidence. Use `/skill:review-design` to review a specification or plan. |
| `/sdlc skills [query]` | Search bundled skills. For Go guidance, try `/sdlc skills coding-go-`. |
| `/sdlc agents` | Check whether the subagent interface is registered. |

```text
/operator --approve=operations --stage operations Prepare a task worktree for CSV export.
/operator --stage spec Draft the CSV export specification in the assigned worktree and stop for scope review.
/operator --approve=plan continue ENG-123 -- Implement the next approved task and return after verification.
/operator --approve=spec --stage plan Draft a plan from the accepted CSV export spec at .tasks/ENG-123/spec.md.
/sdlc plan Use .tasks/ENG-123/spec.md to draft a plan with verification steps and stop for review.
/sdlc build Implement P-001 from .tasks/ENG-123/plan.md. Verify it and return evidence. Do not commit.
/sdlc review Review the current diff against the specification and report findings without editing source.
```

The [dstack stage skills](../skills/dstack/) apply Addy Osmani’s command compositions and bring in pstack methods for architecture, impact analysis, and design rationale as needed. Pi also supports direct invocation, for example `/skill:coding-go-comments`, `/skill:debugging-and-error-recovery`, or `/skill:blast-radius`. See the [composition policy](../skills/dstack/dstack-operator/references/composition.md) and [Pi compatibility notes](compatibility.md).

Use [SkillEvaluator](../skills/README.md#skill-evaluations) to check how a skill affects Pi’s output in paired trials.

## Operator mode and resumption

For a natural-language assignment, Pi starts an operator run with read-only file and Git tools. The agent assesses intent, scope, and existing decisions. The extension maps that assessment to one stage and dispatches the matching `dstack-spec`, `dstack-plan`, `dstack-build`, or `dstack-review` profile in fresh context using pi-subagents. The worker receives the canonical stage skill, assigned workspace, original brief, and captured Git evidence. Operations remain in the parent session. If the backend or required profile is unavailable, the operator pauses instead of executing inline. A readiness question or a pending decision ends at intake. With `--stage`, the user selects the stage and supplies its assignment directly. The tool restrictions for intake and review apply to model tool calls. During delegated execution, a capability ceiling restricts the stage tools; the stage skill governs allowed changes within the assignment. Use `--subagent=false` (or `--inline`) to opt out for one assignment. Delegation and required approvals are the defaults. Continuation follows the selected approval mode and the assignment’s scope.

### Operator approval options

Default mode `--approve-mode=require` pauses between stages for the matching `--approve=<stage>` receipt. With `--approve-mode=auto`, the operator evaluates stage evidence and advances within the original scope without asking for approval. Remediation is bounded by `--max_remediations` (default 3). Delivery always requires a separately authorized operations assignment. Place options before `--stage` and the assignment.


```text
/operator --stage spec Draft the specification
/operator --approve=spec --stage plan Draft a plan from the approved specification
/operator --approve=plan --stage build Execute the approved plan task
/operator --approve=build --stage review Review the candidate
/operator --approve=operations --stage operations Commit the reviewed change and push the named branch
/operator --subagent=false --approve-mode=auto --stage build Implement the authorized assignment
```

See the [shared approval rules](../skills/dstack/dstack-operator/references/composition.md#controller-approval-options).

Use `/operator continue <task-id>` from the task worktree or supply a Markdown record path in place of the ID. Append ` -- <instructions>` to state the next authorized assignment. Include the applicable approval flag before `continue` when advancing a gated stage.

Operator-driven work uses one task record, normally `.tasks/<task-id>/task.md`. It links the brief, spec, plan, assignments, results, and decisions to the workspace. Start a new Pi session in that worktree, point the operator at the existing record, and name the next approved task. The operator checks the record against Git and the available evidence before continuing. See the [task-record contract](../skills/dstack/dstack-operator/references/task-record.md) and [restartable session guidance](../vendor/addy-agent-skills/skills/context-engineering/SKILL.md#restartable-session-boundaries).

With [Linear configured](setup.md#linear-mcp-setup), `/skill:linear-context` can retrieve a brief and related decisions through Pi’s MCP support. The parent can pass source-linked context to workers after retrieving it once.

## Subagents: pi-subagents

Pi-subagents is the delegation backend. It owns child launches, run IDs, steering, and retained continuation. Dstack supplies the profiles and engineering methods. Use `/subagents-guide` for the installed API and `/subagents-fleet` to inspect runs.

While a delegated stage is running, send a normal message or use `/operator <question>` to interact with the operator using your usual Pi tools. The worker continues its assignment. Pi starts any automatic continuation when the parent session is free. Use `/operator --cancel` to cancel the current delegation or a pending continuation.

![Delegation flow. The parent sends a scoped assignment and working directory. A fresh Pi child reads its profile-selected skills and returns artifacts and verification evidence to the parent.](../docs/images/fresh-subagents.png)

### Manual delegation without a parent model call

Use `/run` with both packages loaded. The command uses the current Pi workspace.

```text
/run dstack-review Review the diff against .tasks/ENG-123/spec.md. Return findings and evidence gaps.
/run dstack-build[output=.tasks/ENG-123/results/P-001.md] Execute .tasks/ENG-123/assignments/P-001.md. Do not commit. --bg
```

Operator-controlled stage execution delegates to the corresponding profile by default. For other agent-selected delegation, ask the operator for a named profile and give it the same assignment details. A direct tool launch can specify `cwd` and `options: {context: "fresh"}`. If the session only exposes `subagents_enable`, activate it first. Use run IDs to steer live children or resume eligible retained runs. Preserve needed results in task artifacts. The packaged stages are leaf roles. Further delegation requires an authorized coordinator profile.

### Profile skills

The packaged profiles use `defaultContext: fresh` and `inheritSkills: false`. A fresh child sees its selected skill names and descriptions and reads the instructions as needed. Launching with `--fork` carries the parent prompt and skill catalog. Keep the backend’s `defaultSubagentContext` unset or set to `fresh` for profile-scoped launches.

| Profile | Default coverage | Tool access |
| --- | --- | --- |
| [`dstack-spec`](profiles/spec/agent.md) | Requirements discovery, specification, domain modeling | File inspection and editing |
| [`dstack-plan`](profiles/plan/agent.md) | Task breakdown, architecture, decision records | File inspection and editing |
| [`dstack-build`](profiles/build/agent.md) | Implementation, debugging, verification, Go, performance measurement | File inspection, editing, and shell |
| [`dstack-review`](profiles/review/agent.md) | Code quality, Go, and performance evidence | File inspection |

Build and Review load language-specific guidance progressively from their stage skills when the assignment or candidate diff warrants it. Go guidance covers code quality, comments, concurrency, naming, Testify, testing, and mandatory structural-search evidence. Debugging and critical review guidance are also linked from the corresponding shared stage skills. Build can run a benchmark within its assignment; Review assesses the recorded evidence. See the [performance measurement skill](../skills/performance-measurement/SKILL.md).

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

**Choose a model.** Set `model` under the same per-agent override, or use `subagents.defaultModel` for a shared default. The shipped profiles leave model selection to pi-subagents and the parent session. See [reasoning-effort compatibility](compatibility.md#model-and-reasoning-effort).

## Observability

[MLflow](../observability/mlflow/README.md) is the session tracing backend. The tracing extension exports to the local MLflow server when enabled.
