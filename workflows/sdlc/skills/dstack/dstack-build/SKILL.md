---
name: dstack-build
description: Implement the assigned task using Addy incremental implementation and TDD, applying relevant specialist skills and checking unexpected design or impact risks.
---

# Dstack implementation

Accept an implementation assignment, inline or by file path. A task ID may be shorthand when its plan and contract are clear. Read and preserve the assignment before implementing; return a result against its acceptance criteria.

Read [composition](../dstack-operator/references/composition.md), then Addy's complete `build` command and its incremental-implementation and test-driven-development skills. Preserve both single-task and explicitly selected auto modes, their verification, and their scope/approval conditions. TDD is included; do not ask the user to request it separately.

Confirm the exact project/worktree, task, relevant spec/plan, and baseline changes. Use Addy's context-engineering and source-driven-development when context or APIs need validation, plus applicable domain skills. Work in the assigned worktree throughout; do not silently switch to the toolkit or another checkout.

Default to the named task, or the next pending task when none is named, and stop for feedback after its verification. If scope/design is missing or materially contradicted by the code, resolve it through the spec/plan wrappers instead of inventing approval. Existing approval still counts. Honor an explicit approved whole-plan assignment through Addy's auto flow rather than adding a second controller.

For newly discovered architectural uncertainty, apply pstack architect before committing to a shape. For risky indirect behavior, apply blast-radius and include its concrete proof in verification. Do not reopen settled design or start parallel candidates without a material reason and applicable authorization.

Before any commit, apply the shared [commit policy](../dstack-operator/references/composition.md#commits): explicitly load Addy's Git skill and use Conventional Commits.

Report what changed, acceptance/verification evidence, any remaining limitations, and commit status. Do not call an unverified task complete or proceed to another task in single-task mode.
