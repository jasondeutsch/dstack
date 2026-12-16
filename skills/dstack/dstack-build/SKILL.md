---
name: dstack-build
description: Implement the assigned task using Addy incremental implementation and TDD, applying relevant specialist skills and checking unexpected design or impact risks.
---

# Dstack implementation

Accept an implementation assignment, inline or by file path. A task ID may be shorthand when its plan and contract are clear. Read and preserve the assignment before implementing; return a result against its acceptance criteria.

Read [composition](../dstack-operator/references/composition.md), then Addy's complete [build command](../../../vendor/addy-agent-skills/commands/build.toml) and its [incremental-implementation](../../../vendor/addy-agent-skills/skills/incremental-implementation/SKILL.md) and [test-driven-development](../../../vendor/addy-agent-skills/skills/test-driven-development/SKILL.md) skills. Preserve both single-task and explicitly selected auto modes, their verification, and their scope/approval conditions. TDD is included; do not ask the user to request it separately.

Confirm the exact project/worktree, task, relevant spec/plan, and baseline changes. Use Addy's [context-engineering](../../../vendor/addy-agent-skills/skills/context-engineering/SKILL.md) and [source-driven-development](../../../vendor/addy-agent-skills/skills/source-driven-development/SKILL.md) when context or APIs need validation, plus applicable domain skills. Work in the assigned worktree throughout; do not silently switch to the toolkit or another checkout.

Default to the named task, or the next pending task when none is named, and stop for feedback after its verification. If scope/design is missing or materially contradicted by the code, resolve it through the spec/plan wrappers instead of inventing approval. Existing approval still counts. Honor an explicit approved whole-plan assignment through Addy's auto flow rather than adding a second controller.

For newly discovered architectural uncertainty, apply pstack [architect](../../../vendor/pstack/skills/architect/SKILL.md) before committing to a shape. For risky indirect behavior, apply [blast-radius](../../../vendor/pstack/skills/blast-radius/SKILL.md) and include its concrete proof in verification. Do not reopen settled design or start parallel candidates without a material reason and applicable authorization.

When changing a stateful operation that can retry or restart, apply pstack's [Make Operations Idempotent](../../../vendor/pstack/skills/principle-make-operations-idempotent/SKILL.md). Verify both a repeated successful run and recovery after a relevant partial failure. If concurrent actors can write the same state, apply [Separate Before Serializing Shared State](../../../vendor/pstack/skills/principle-separate-before-serializing-shared-state/SKILL.md). Use independent write targets where the assignment permits and verify concurrent behavior against the required ownership or serialization invariant.

## Failed checks and diagnosis

For a failed check, runtime error, or contradictory behavior, read Addy's [debugging and error recovery](../../../vendor/addy-agent-skills/skills/debugging-and-error-recovery/SKILL.md) and [evidence-based debugging](references/debugging.md). Preserve the original failure, distinguish application defects from environment/tool failures, and use discriminating experiments rather than repeated retries.

## Language-specific guidance

Determine applicable languages from the assigned files and actual changes, not the repository's entire technology inventory. For Go source, tests, module or Go-specific build changes, or changes to inputs that generate Go code, **read [Go implementation and verification](references/go.md)** before implementation; if Go changes are discovered during build, load it before continuing. Reconcile applicability against the final diff before returning. This reference includes mandatory Go ast-grep verification. Load only applicable language references and the specialist skills they identify.

Apply [structural search](../../structural-search/SKILL.md) for syntax-aware investigations or project structural checks outside that Go-specific contract. Record applicable scans with the build verification evidence.

Before any commit, apply the shared [commit policy](../dstack-operator/references/composition.md#commits): explicitly load Addy's [Git skill](../../../vendor/addy-agent-skills/skills/git-workflow-and-versioning/SKILL.md) and use Conventional Commits.

Report what changed, acceptance/verification evidence, any remaining limitations, and commit status. Do not call an unverified task complete or proceed to another task in single-task mode.
