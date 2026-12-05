# Pi execution compatibility

Apply the selected upstream prompt/skill subject to the user's assignment and project instructions. This note maps harness operations; it does not replace the engineering method.

- Resolve skill and persona paths through the [shared source catalog](../config/sources.json). Apply referenced methods directly. Upstream command names do not imply matching Pi slash commands.
- Use the separately installed pi-subagents package for upstream Task/Agent/delegation calls. Read `/subagents-guide` or `subagent({action:"guide"})` and the installed tool schema. In release 0.90.0, call `subagents_enable` first if only the activation tool is exposed. Do not use the former shell CLI or `--no-extensions` recipe.
- Give children a bounded, standalone assignment with explicit cwd, relevant method/artifact paths, acceptance criteria and available evidence, authority, and stopping point. Include the observed branch and HEAD and any relevant staged, unstaged, or untracked changes. Select fresh context when passing deliberate inputs. Builtin profiles may need absolute wrapper paths or documented skill-loading options. Preserve project instructions and apply the assigned SDLC method.
- Readonly review needs an appropriate tool contract, not merely a role name. Inspect the selected agent configuration. Shell access is not an OS sandbox; executable proof needs corresponding capabilities. Report missing tools/browser/MCP checks as unverified.
- Local Pi children replace Cursor cloud environments. Separate concurrent writers and mutable runtime resources. Use the existing workspace helper for SDLC swarm/arena and pass each workspace as cwd; do not simultaneously request backend-managed worktree provisioning for the same participant.
- Nested delegation is supported only for explicitly authorized coordinator profiles with subagent capability, within inherited depth/agent limits. Default worker/reviewer/delegate profiles are not assumed to have it. Swarm/arena can run in the main session or an authorized coordinator child. Use contact_supervisor for decisions and the backend's reply mechanism; do not impersonate human approval.
- The operator owns the task record and final acceptance assessment. Children return results and source evidence. Inspect actual artifacts; runtime completion does not prove acceptance. Preserve needed results before stop or cleanup; use status, steer, resume, and stop according to the installed guide, not assumptions about process persistence.

## Stage profiles

Use `dstack-spec`, `dstack-plan`, `dstack-build`, or `dstack-review` for the corresponding delegated stage. Launch with fresh context and an explicit working directory. For direct tool dispatch, pass the directory as `cwd`. The slash command `/run` works in the session workspace. Use the selected profile's resolved model unless the assignment calls for an override.

Use the [parallel launch guide](parallel-launches.md) for swarm and arena tool calls. Follow the recovery guidance below for interrupted runs.

## Delegated results and recovery

Ask children to keep reads and reports bounded. Return findings with file and line references, changed paths, check outcomes, and evidence gaps. Keep full logs or large evidence in files when they are needed. Bind important reports to an explicit task-approved path with the backend's documented output option. Use a file-only return when the parent needs only the path. Check the saved report when a completion notice is truncated.

Before editing, read the current target files from the assigned worktree. If the task baseline changes outside the assignment or an edit fails because the file no longer matches, recheck HEAD, relevant working changes, and current file contents before attempting another edit. Pause affected edits if ownership or the effect on scope is unclear. On timeout, truncation, or interruption, inspect run state, retained artifacts, and the actual diff/index before continuing. Resume only with valid context and a bounded remainder. If a writer cannot continue, confirm that it has stopped before taking over the same worktree or assigning a replacement writer. The operator may finish authorized edits directly. Use a separate reviewer when independent review is required.

## Model and reasoning effort

Use the profile's resolved model and effort by default. When changing a model, check the effective effort because a profile or settings override may still apply. Use the installed backend guide and tool schema for per-run selection. For direct launches, pi-subagents 0.90.0 documents an effort suffix in the model field, such as `provider/model:medium`. Choose an effort accepted by that model and provider. Use a short, read-only launch to confirm an unfamiliar pairing before assigning long or consequential work. Check the effective model and effort reported for that run when available.

If a provider rejects the model or effort, inspect the error and effective configuration before retrying. Change the rejected pairing or use a known-compatible fallback. If neither is available, report the launch failure and follow the applicable recovery path above.

User and project authorization governs commits, integration, external writes, deployment, and cleanup. Existing approval remains valid. No SDLC scheduler, workflow database, or custom agent runner is introduced.
