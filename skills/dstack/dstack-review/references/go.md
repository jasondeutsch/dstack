# Go review and verification evidence

Apply this reference in addition to the parent [review method](../SKILL.md) when the reviewed diff includes Go source, modules, tests, Go-specific build configuration, or inputs that generate Go code. Review the exact candidate, applicable module version, build tags, relevant consumers, specification and verification artifacts. Do not load Go guidance merely because the repository contains Go.

## Specialist methods

Read [Go code quality](../../../coding-go-code-quality/SKILL.md) and [Go testing](../../../coding-go-testing/SKILL.md) for source changes. Load additional methods only when the affected code warrants them:

| Concern | Method |
| --- | --- |
| Ownership, cancellation, goroutine lifecycle, shared state | [Go concurrency](../../../coding-go-concurrency/SKILL.md) |
| Exported APIs, package and identifier names | [Go naming conventions](../../../coding-go-naming-conventions/SKILL.md) |
| Public contracts and comments | [Go comments](../../../coding-go-comments/SKILL.md) |
| Testify-based tests and mocks | [Go Testify](../../../coding-go-stretchr-testify/SKILL.md) |

Assess correctness and failure paths, idiomatic Go, ownership and concurrency, compatibility, and test adequacy through the parent review's five axes. Check actual scope and behavior; avoid flagging preferences as defects.

## Required evidence assessment

- Check documented project build, test, lint and applicable race/lifecycle evidence for the current candidate. Review coverage of the changed behavior and record gaps separately from confirmed defects.
- If generator inputs changed, verify that the project’s generator ran after the final input edit and that the build evidence covers the candidate, the generated diff, and any removed definitions. Flag missing, stale, or failed regeneration evidence as a verification blocker.
- For every affected Go source file, **verify that the build ran the dstack Go ast-grep advisory pack**. Read the [structural-search skill](../../../structural-search/SKILL.md) and [Go pack instructions](../../../../rules/go/README.md). Compare the recorded base/candidate, command, config, paths and result with the reviewed diff. Include in-scope untracked source and rename destinations; exclude deletions. For module/config-only changes without affected source, verify the stated reason for non-applicability.
- A successful project lint result is not evidence of ast-grep execution. A zero-match scan still requires evidence. Missing, failed, incomplete or stale required scan evidence is a blocking verification finding; distinguish missing evidence from proof that execution was skipped.
- Assess actual rule findings against the changed code, Go version, symbol identity and relevant behavior. Advisory matches are not automatically blocking defects; distinguish pre-existing matches from introduced issues. Cite the specific rule ID and source location for actionable findings.

Review must remain read-only. If permitted, independently run bounded scans and report the actual execution separately. If the reviewer cannot execute them, return the verification gap to the operator for build remediation. Do not repair findings, change rules, or alter task records to manufacture passing evidence. The operator adjudicates findings and authorizes any subsequent build.
