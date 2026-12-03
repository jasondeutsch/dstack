---
name: coding-go-naming-conventions
description: Choose or review Go names for packages, files, imports, identifiers, APIs, errors, constants, and tests. Use for new names, naming feedback, or deliberate renames in Go code.
license: MIT
---

# Go naming conventions

Read the project rules and nearby declarations, then inspect representative call sites. Use the established term for each domain concept. Name the thing a caller needs to understand and omit words already supplied by the package, receiver, or local context. Prefer `token.Parse` over `token.ParseToken` when the package already provides the subject.

Use MixedCaps for ordinary Go identifiers and preserve initialisms as units, as in `userID`, `HTTPClient`, and `urlPath`. Keep names short in a small, obvious scope, and give public or long-lived names enough detail to distinguish their roles. Use the project's conventions for generated names and externally defined contracts.

Read the reference that matches the naming decision:

| Decision | Reference |
| --- | --- |
| Package and directory names, filenames, import aliases | [Packages and files](references/packages-files.md) |
| Variables, parameters, booleans, receivers, initialisms | [Identifiers](references/identifiers.md) |
| Functions, methods, constructors, options, and named results | [Functions and methods](references/functions-methods.md) |
| Interfaces, structs, constants, enums, and errors | [Types and errors](references/types-errors.md) |
| Test functions, table-driven cases, and fixture helpers | [Test naming](references/testing.md) |

For an existing name, check whether the change affects consumers, interface satisfaction, imports, generated code, or wire and storage names. Treat exported names and import paths as compatibility decisions. For an authorized rename, use the project's symbol-aware tooling when available, inspect the diff, and run relevant checks. In review, explain the concrete readability or compatibility impact and suggest a precise name.

[Resources](RESOURCES.md)
