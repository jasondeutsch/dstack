# Task workspace and delivery operations

## Workspace decision and observations

At task intake, inspect repository identity, branch, HEAD, staged/unstaged/untracked changes, and `git worktree list --porcelain`. Apply the packaged [worktree-status skill](../../../worktree-status/SKILL.md) when a richer inventory or binding check is useful. Record the chosen checkout, base ref and resolved commit, primary-checkout versus dedicated-worktree mode, reason, and known human/agent sharing in the task record. Do not infer exclusive ownership from a clean checkout. Report stale entries; inspect their ownership and preservation needs before proposing cleanup. Do not prune other tasks' entries automatically.

Use an existing appropriate task branch in the primary checkout when execution is sequential, sharing is understood, and its runtime bindings make that preferable. Create/reuse a dedicated worktree when independent live branches, concurrent writers, interference risk, or the user require it. Branch separation alone does not isolate a human and agent writing in the same checkout. Document the decision rather than requiring a new worktree for every substantial task.

Inspect effective runtime configuration before using a new path: ports, databases, volumes, environment, and IDE assumptions. Compose project names may come from explicit configuration or directory defaults. Record whether resources are intentionally shared or task-specific; a new worktree does not guarantee safe runtime isolation. Do not start or destroy a second environment merely to validate workspace setup.

Record the observed branch/HEAD and relevant index/working-tree changes at setup and meaningful checkpoints. Reconcile them after human pauses or resumption, and immediately before committing or integrating. If they changed outside the assignment, inspect the actual diff/history, preserve the changes, and reassess affected tests/reviews. Stop dependent mutations if ownership or intent is unclear. Do not reset, rebase, amend, or restage unrelated work to restore an expected snapshot. HEAD alone is insufficient when tracked or untracked task files are dirty; describe or fingerprint the relevant working state as well. Worktree sharing remains cooperative, not a filesystem lock.

## Resources created by the assignment

Track created temporary worktrees, containers, processes, and evidence files in the task record's continuation section: identity/path, purpose, ownership, and cleanup condition. Do not claim pre-existing resources as owned by this task. At assignment completion, cancellation, or session handoff, remove owned disposable resources when authorized and safe, or record why they remain and who must handle them. A human decision checkpoint is not a requirement to tear down an environment needed for continuation.

Preserve source changes and required evidence before cleanup. Use normal Git worktree removal for existing worktrees; pruning stale administrative entries is a separate operation. Never force-remove dirty worktrees or delete shared volumes/data as routine cleanup. Retained evidence paths must be accessible to the next executor; replace temporary-only references with a preserved artifact or record the limitation.

## Publication readiness

PR summaries are drafts until reconciled with the final publication candidate. Before an authorized push/PR creation/update, resolve the actual target base and head, inspect the current commit log and diff, and refresh the description from those facts, human decisions, and the acceptance evidence. Use the project's PR template when present. A saved description is optional; keep it under the canonical task directory when used. Do not create a new generator or assume every project needs `PR-DESCRIPTION.md`.

Prefer concrete behavior and relevant checks over volatile commit counts or diff statistics. Include only evidence that supports the associated claim, its tested revision/working state, material limitations, and relevant human overrides. Distinguish a passing assertion from a setup/build failure. If code or the target comparison changed since review/tests, reassess affected checks rather than carrying forward stale approval. Artifact-only changes need not trigger unrelated checks; identify what changed. Refresh factual metadata again if the branch changes before publication.

When the assignment or project requires independent review, keep readiness pending and stop publication while the applicable review is missing, stale, or has unresolved blocking findings. Use the shared [review provenance requirements](composition.md#supporting-methods) to confirm that a separate review session covered the candidate's relevant diff and working state. Proceed after the requirement is satisfied or the user explicitly waives it within their authority. Record the report and its coverage or the waiver and its scope in the existing task record.

For slices extracted from another branch/tip, record the source revision and verify intended per-file parity where verbatim extraction is the requirement. Explain intentional deviations; do not impose parity on ordinary new implementation work.

Preparing a summary does not authorize publishing it. If publication is not assigned, record readiness and return control without repeating suppressed reminders. Perform final task-record updates before preserving/committing artifacts; report any later local record changes instead of silently publishing a stale candidate.

## Communication preferences

Record explicit dismissal or reminder preferences in the task record's continuation section, including the affected item and any condition for resurfacing it. Keep an unresolved action distinct from whether it should be mentioned in turn summaries. A dismissed push reminder does not authorize a push or imply the task is accepted. Honor the preference until the user asks, its stated condition occurs, or materially new information requires attention; do not repeatedly prompt for the same authorization.

Record consequential human overrides in the existing decisions section when given, including their source/date, authorized scope, and the decision they supersede. Carry the ruling into the affected spec, plan, acceptance criteria, and active assignments before dependent work continues. Steer active children with the new ruling or stop them if they cannot safely continue under it. Reassess affected evidence, verify the updated behavior where it is observable, and link the resulting evidence and any commit when available. Preserve an existing append-only task journal if the project uses one.
