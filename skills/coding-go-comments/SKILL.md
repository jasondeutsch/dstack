---
name: coding-go-comments
description: This skill is MUST be used when writing Go programming language comments. Write, edit, or review Go comments  for source files or pasted Go code, including comment-only requests. Use for package and exported API documentation, Deprecated notices, and cleanup of inline or test comments. Preserve comments that explain invariants, constraints, or workarounds.
license: MIT
---

# Go comments

Two jobs, in order of how often they go wrong:

1. Inside function and test bodies, keep only comments that carry something the code cannot show. The default is no comment.
2. On exported declarations, write doc comments that state the caller's contract.

## Before writing

Read the declaration, its implementation, its callers, and relevant tests before stating what an API promises. Compare any existing comment with the code. If they conflict, or the behavior is ambiguous, report that and leave the disputed behavior unpromised in the new comment.

Keep comment-only edits to comments: no renames, signature changes, or unrelated reformatting. Where the repository has its own conventions (line width, tone, issue link format), follow them over the defaults here.

## Implementation comments (the default is no comment)

Run this pass on every file in scope, including comments that already exist. A comment's presence is not evidence that it earns its place.

1. List every comment inside function bodies and test bodies. `rg -n '^\s+//' file.go` finds indented comments. Skip struct field docs and doc comments on declarations.
2. For each one, decide keep or delete using the tests below.
3. Delete what fails. For each kept comment, write a one line reason for the report.

Keep a comment only if a maintainer who skipped it could plausibly make a wrong change. The qualifying cases are:

- an invariant or ordering constraint (lock order, initialization order, "must run before X")
- a concurrency or aliasing hazard on a specific line
- a compatibility constraint (wire format, on disk layout, public behavior that must not change)
- a non-obvious decision, where the obvious alternative is wrong and the reason is not visible
- a temporary workaround, with an issue link or removal condition

Delete a comment that:

- restates the next statement, or the assertion that follows it
- describes the premise or scenario of a test (the test or subtest name carries it)
- describes production behavior that is documented on the production code
- explains a fixture value that a named constant or helper would explain
- narrates history, an alternative implementation, or the review discussion
- sits above lines it does not describe

When a better name or a small restructure would remove the need for a comment, a comment-only edit deletes the comment and reports the suggested change. Outside comment-only scope, make the change.

Style for the comments that remain:

- Write impersonal, declarative statements in the present tense. Do not use first person, address the reader, or write conversationally ("note that", "basically", "so we").
- Use one or two short sentences. State the reason, not the mechanism the code already shows.
- Put a temporary explanation beside the workaround, with the project's convention for linking an issue or recording a removal condition, such as `TODO(owner)`.

Tests:

- Put the scenario and intent in the test name, subtest names, and assertion messages. A comment that explains why the test exists, or which production behavior it exercises, is deleted.
- Do not comment setup. Move a fixture's explanation into a named constant or helper.
- Comment a test line only for a hazard the reader cannot infer, such as an ordering dependency or a deliberate sleep, and place the comment on that line.
- Express conditions such as "needs Docker" or "skipped with -short" in code (`testing.Short()` with `t.Skip("reason")`), not in prose.

Placement:

- A comment directly above the `package` clause is the package comment. Never put file notes there. Attach a note to the declaration it describes, or separate it from the package clause with a blank line.

Toolchain comments:

- Preserve the meaning, spelling, placement, and required blank lines of `//go:build`, `//go:embed`, `//go:generate`, `//go:noinline` and similar directives, `//nolint` and `//lint:ignore`, and a cgo preamble above `import "C"`.
- Keep license headers and `// Code generated ... DO NOT EDIT.` notices intact. For a generated file, make an authorized documentation change in its source or generator, not in the output.

## Examples: delete

Restates the code:

```go
// Before
// increment the counter
count++

// After
count++
```

Test premise above unrelated setup. The scenario belongs in the test name:

```go
// Before
// Retries must stop once the context is cancelled.
r := NewRetrier(cfg)

// After
func TestRetrier_StopsWhenContextCancelled(t *testing.T) {
	r := NewRetrier(cfg)
}
```

Fixture explained by a comment. Name the fixture:

```go
// Before
// One body that decodes as both the v1 and v2 listing formats.
fmt.Fprint(w, `{"data":[{"id":"m1"}],"items":[]}`)

// After
const bothFormatsBody = `{"data":[{"id":"m1"}],"items":[]}`
fmt.Fprint(w, bothFormatsBody)
```

History and alternatives:

```go
// Before
// This used to be a map, but a slice is faster for small inputs.
items := make([]item, 0, n)

// After
items := make([]item, 0, n)
```

Assertion restated, with an imagined alternative. Put the intent in the message:

```go
// Before
// The key is namespaced: hashing the bare name must give a different value.
require.NotEqual(t, hashKey(name), fnv64a(name))

// After
require.NotEqual(t, hashKey(name), fnv64a(name), "key must be namespaced")
```

File note where it reads as the package comment. Express the condition in code:

```go
// Before

package store

// These tests need a real database and are skipped with -short.

// After
func requireDB(t *testing.T) {
	t.Helper()
	if testing.Short() {
		t.Skip("requires a database")
	}
}
```

Verbose. Keep the reason, drop the mechanism and the aside:

```go
// Before
// We close the connection last because the in-flight job still uses it, so
// closing it first would make the job fail partway through.
defer conn.Close()

// After
// Close last: the in-flight job still uses the connection.
defer conn.Close()
```

## Examples: keep

Ordering constraint, with the consequence:

```go
// Lock order is c.mu, then shard.mu. The reverse order deadlocks with Put,
// which holds c.mu while it resizes a shard.
c.mu.Lock()
c.shards[i].mu.Lock()
```

Aliasing hazard on a line:

```go
// Copy first: buf is reused by the reader after Next returns.
msg := append([]byte(nil), buf...)
```

Compatibility constraint:

```go
// Field order is part of the on disk format. Append new fields at the end.
type header struct {
	Magic   uint32
	Version uint16
}
```

Workaround with a removal condition:

```go
// TODO(owner): remove once the minimum supported Go version is 1.23.
// The loop variable is shared across iterations before then.
x := x
```

Non-obvious decision where the obvious alternative is wrong:

```go
// Strict comparison: a token that expires exactly now is already invalid.
if !now.Before(tok.ExpiresAt) {
	return errExpired
}
```

## Document the caller's contract

- Document the exported declarations in the assignment's scope. Place each doc comment directly above its declaration with no empty line between them.
- Begin with a complete sentence that names the symbol as its subject ("Span represents...", "Length returns..."). That first sentence is the summary shown by `go doc` and pkg.go.dev, so it should make sense alone. One sentence is enough when the contract is simple.
- Give each library package exactly one package comment, beginning `Package name`. Put a longer overview in `doc.go` or the existing location. For a command, begin with the program name and describe what it does.
- For functions and methods, describe the result or observable effect. For a boolean predicate, use "reports whether". Add what callers need to use the API correctly: units, error and partial result behavior, ownership and aliasing, blocking, cancellation, and concurrency safety. When callers are expected to match an error, name it with a doc link such as [ErrNotFound].
- For types, say what a value represents and whether the zero value is usable when that matters. State guarantees and restrictions on concurrent use. Document exported fields in the type comment or on the fields. Related constants or variables can share a group comment, with a note on each member whose meaning differs.
- Keep implementation detail out of exported doc comments. They describe the contract, not how it is met.
- Treat a deprecation as part of the public contract. Use a separate paragraph beginning `Deprecated: ` and name the replacement or migration path if one exists. Tools such as staticcheck and gopls flag callers of deprecated identifiers, so add the notice only when the user has said the identifier is deprecated, and do not invent a replacement.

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

## Check what Go renders

- Separate paragraphs with an empty comment line. Use `# Heading` for a standalone heading, with an empty comment line before and after it.
- Link symbols with `[Name]`, `[Type.Method]`, or `[pkg.Name]`. For external links, write `[text]` in the prose and add `[text]: https://...` definitions at the end of the comment.
- Keep wrapped prose flush with its paragraph. Indent list items and preformatted examples deliberately, because indentation is syntax in doc comments.
- For nontrivial usage, prefer an `ExampleXxx` function in a `_test.go` file over a long code block in the comment, since `go test` checks it. Only add one if tests are in scope.
- gofmt rewrites doc comments (list markers, indentation, headings). Run `gofmt -d` on edited files and keep its output.
- Confirm that no comment sits directly above a `package` clause unless it is the package comment, and that at most one file in the package has one.
- Verify with `go doc .` or `go doc Type.Method`, run `go build ./...`, and read the diff to confirm that only comments changed, that each comment still attaches to the intended declaration, and that directives kept their meaning. If the repository enforces doc comment form with a linter (staticcheck ST1020 to ST1022, revive exported), run it.

## Report

End with a short list:

1. Comments deleted, grouped by reason.
2. Comments kept inside bodies, each with a one line reason.
3. Suggested renames or restructures that were out of scope.
4. Conflicts found between existing comments and the code.

[Sources and license](RESOURCES.md)
