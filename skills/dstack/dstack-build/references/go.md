# Go implementation and verification

Apply this reference in addition to the parent [build method](../SKILL.md) for changes to Go source, modules, tests, Go-specific build configuration, or inputs that generate Go code. Establish the affected package/module boundaries, project Go version, required build tags and documented checks. Do not load Go guidance merely because a mixed-language repository contains Go.

## Specialist methods

Read [Go code quality](../../../coding-go-code-quality/SKILL.md) and [Go testing](../../../coding-go-testing/SKILL.md) for source changes. Load the remaining methods only for a relevant task:

| Concern | Method |
| --- | --- |
| Goroutines, channels, shared state, context or shutdown | [Go concurrency](../../../coding-go-concurrency/SKILL.md) |
| Names and public interfaces | [Go naming conventions](../../../coding-go-naming-conventions/SKILL.md) |
| Source/API comments | [Go comments](../../../coding-go-comments/SKILL.md) |
| Existing Testify tests | [Go Testify](../../../coding-go-stretchr-testify/SKILL.md) |

Follow the parent method and project conventions for implementation. Preserve the module's supported language version and use its existing formatting, dependency and test tooling.

## Verification contract

If the change touches inputs to a Go code generator, such as schema or query files, run the project’s documented generator after the final input edit and before verifying the candidate. Inspect the generated output diff and confirm that any intentionally removed definitions are absent from the expected output. Record the command, result, generated paths, and removal checks in the existing build evidence for the candidate. Report a failed or unavailable required regeneration as incomplete verification.

Before declaring a Go task complete:

1. Format changed Go source and run the project-prescribed build, tests and lint commands at the appropriate scope. Add targeted regression tests for changed behavior. Exercise applicable race/lifecycle checks for concurrent code when supported; report any unavailable or unexecuted check separately. Use [project verification](../../../project-verification/SKILL.md) where real application behavior is an acceptance requirement.
2. After final edits, identify the affected Go source files against the assigned base: include additions, modifications, rename destinations and in-scope untracked files. Exclude deleted files. Reconcile the exact candidate and include tests. For a change solely to module metadata or build configuration without affected source, state why the bundled scan is not applicable; follow any broader project-required scan.
3. **Run the dstack Go ast-grep advisory pack on every affected Go source file.** Read the [structural-search skill](../../../structural-search/SKILL.md) and the [Go pack instructions](../../../../rules/go/README.md). This is a separate required execution step even when native lint and tests pass. Use the default advisory config, not the discovery config. Pass explicit paths from the target worktree; do not submit an empty path list.
4. Record scan evidence in the task result/verification artifact: tool version, base and exact candidate state, command and config, scanned paths, status, result count, and rule IDs/locations for findings. Record the actual scan output or a durable reference as appropriate. Inspect applicable findings against Go version, semantics and scope. Do not apply blanket rewrites. Findings remain advisory unless project policy or acceptance criteria require a change.

Use these distinct scan outcomes:

| Outcome | Meaning |
| --- | --- |
| Completed, no findings | Required paths were scanned and no rule reported a match. |
| Completed, findings | Required paths were scanned; record and assess the findings. |
| Incomplete | Missing tool, failed scan, missing evidence, skipped required paths, or stale results. |
| Not applicable | No affected Go source; state the reason. |

An incomplete required scan is a verification blocker, not a passing result. No source checkout or tool installation is authorized merely by this reference. Report unavailable tooling explicitly. Re-run the scan and impacted project checks after remediation; old evidence does not verify a changed candidate.
