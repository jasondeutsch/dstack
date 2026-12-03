---
name: coding-go-comments
description: Write, edit, or review Go source comments, including package and exported API documentation, deprecation notices, and explanations of implementation invariants.
license: MIT
---

# Go comments

Read the declaration, implementation, callers, and relevant tests before writing what an API promises. Keep comment-only edits scoped to comments. Flag conflicting evidence and leave ambiguous behavior unpromised.

## Document the caller's contract

- Document exported declarations within the assignment's scope. Place doc comments directly above the declarations they describe, with no empty source line between the comment and declaration. Start with a complete sentence that names the symbol as its subject. A one-sentence comment is enough when the contract is simple.
- Give a library package one package comment, introduced with `Package name`. Use the existing location or `doc.go` for a longer overview. For a command, introduce it by its program name and describe its behavior.
- For functions and methods, describe the result or observable effect. For a boolean predicate, use wording such as “reports whether.” Add the details callers need to use the API correctly, such as units, error and partial-result behavior, ownership, aliasing, blocking, or cancellation.
- For types, explain what a value represents and whether its zero value is usable when that matters. Document guarantees and restrictions on concurrent use where they apply. Explain exported fields in the type comment or at the fields themselves. Related constants or variables can share a group comment, with per-member notes for meaningful differences.
- Treat a deprecation as part of the public contract. Use a separate paragraph beginning with `Deprecated: ` and identify the replacement or migration when one exists.

## Write implementation comments where they earn their place

Put reasoning near the code it protects. Explain an invariant, lock order, compatibility constraint, or surprising decision in terms a maintainer can verify. Prefer a clear name or expression when a comment would merely translate the statement into English. Place temporary explanations beside the workaround and use the project's convention for linking an issue or removal condition.

Preserve the meaning, spelling, placement, and required blank lines of toolchain comments such as `//go:build`, `//go:embed`, and `//go:generate`. Keep generated-file notices and license headers intact. When a file is generated, use its source or generator for an authorized documentation change.

## Check what Go renders

- Separate doc paragraphs with an empty comment line. Use `# Heading` for a standalone heading and Go doc links such as `[Type.Method]` or `[io.Reader]` for symbols. Use reference-style definitions for external links.
- Keep wrapped prose flush with its paragraph. Indent list items and preformatted examples deliberately. Go doc comments have their own syntax, including rules for indentation and links.
- Run `gofmt` on edited Go files and inspect the diff for unrelated changes. In the package, check `go doc .` or `go doc Type.Method` as appropriate. For comment-only changes, verify that the comment still attaches to the intended declaration and that any directives retain their meaning.

## Example

```go
// Package spans describes byte ranges within a document.
//
// # Range endpoints
//
// A [Span] includes its start offset and excludes its end offset. Both offsets
// are nonnegative.
package spans

// Span represents a half-open byte range. Its zero value is an empty span.
type Span struct {
	// Start is the inclusive byte offset.
	Start int
	// End is the exclusive byte offset.
	End int
}

// Length returns the signed distance between the endpoints in bytes.
// It returns a negative value if the endpoints are reversed.
func (s Span) Length() int { return s.End - s.Start }

// Size returns the signed length of s in bytes.
//
// Deprecated: Use [Span.Length].
func (s Span) Size() int { return s.Length() }
```

[Sources and license](RESOURCES.md)
