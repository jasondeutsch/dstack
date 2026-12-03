---
name: coding-go-testing
description: Choose, write, run, and review Go tests for application behavior. Use for regression coverage, test boundaries, concurrency evidence, and Testify assertions, mocks, or suites in projects that already use them.
license: MIT
---

# Go testing

Read the assignment and the nearest relevant tests first. Identify the application contract, a plausible regression, and the lowest-cost boundary where that regression becomes observable. Reuse an existing check or extend its cases when that gives the same evidence. For a behavior-preserving change, run the existing checks and add coverage only for a specific gap. For a bug fix, prefer a reproduction that fails on the old code for the expected reason.

Use [test design and evidence](references/test-design.md) to choose the test boundary, make the failure reproducible, and assess what a run proves. Use real application code at that boundary. A database-backed test earns its cost when the behavior depends on the application's interaction with the database, such as atomic updates or rollback.

Follow the package's assertion and fixture conventions. Read [coding-go-stretchr-testify](../coding-go-stretchr-testify/SKILL.md) when the relevant tests already use Testify or the project has selected it. Keep standard-library tests where that is the local convention. Use existing doubles and lint configuration where applicable.

In review, identify missing application coverage alongside duplicated, weak, or unstable assertions. Check whether the cited test exercises the path it claims to cover. Run targeted checks when practical and report findings without repairing the submitted source or tests. Record the working directory, command, result, and relevant environment limits.

[Resources](RESOURCES.md)
