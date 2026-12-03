---
name: coding-go-code-quality
description: Write or review idiomatic Go with clear names and interfaces, useful error handling, safe data ownership, and appropriate security boundaries.
license: MIT
---

# Go code quality

Read the project instructions, `go.mod`, relevant packages, and tests before editing or reviewing. Respect the project's Go version and dependency strategy. Avoid broad upgrades, global toolchain changes, generated binaries in source, and unrelated restructuring. Use small interfaces near their consumer and give goroutines an explicit lifecycle.

In coding mode, implement the agreed change; in review mode, inspect and report without repairing source. These instructions do not grant permission to install tools or expand the task.

Use gofmt and existing lint configuration for mechanical checks. Judge names, package cohesion, control flow, and interfaces by whether they make the behavior easier to understand. Avoid arbitrary function-size rules, blanket wrappers, and abstractions without a real consumer.

Use [coding-go-naming-conventions](../coding-go-naming-conventions/SKILL.md) when the assignment calls for choosing, reviewing, or changing Go names.

Use [coding-go-comments](../coding-go-comments/SKILL.md) when the assignment calls for writing or reviewing Go source comments.

Read [toolchain and dependencies](references/toolchain-and-dependencies.md) when a Go decision depends on a language version, package API, or dependency behavior.

Inspect error paths as carefully as success paths. Preserve useful causes where the contract needs them, handle failures at a useful boundary, and distinguish not-found, invalid input, and unavailable dependencies when behavior differs. Check nil and empty values, aliasing, cleanup, and accidental exposure of sensitive information.

Read [clarity, errors, and data safety](references/clarity-and-errors.md) for API or stateful code. Read [security boundaries](references/security-boundaries.md) when the change handles user input, authentication, files, commands, templates, or network requests. Resolve links from this skill's source directory.

Reviewers must show a concrete defect or maintenance consequence; personal preference is not a blocking finding. [Resources](RESOURCES.md)
