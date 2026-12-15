---
name: structural-search
description: Use ast-grep to map source files, answer syntax-aware code questions, and check changed Go files with dstack's advisory rules. Interpret structural scan evidence during review.
---

# Structural search

Use structural search when the question depends on code shape, such as call arguments, enclosing declarations, or import syntax. Start with the smallest relevant source scope. Use text search for literal strings and use compiler-backed tools when the answer depends on symbol identity, types, or call graphs.

## Search and outline

Use the tools available in the assignment. When shell access and `ast-grep` are available, use `ast-grep run` for a syntax pattern, `ast-grep scan` for relational or composite rules, and `ast-grep outline` for declarations and source locations when the installed version supports it. Use the local references below only when the task needs additional detail. Routine use requires no HTTP requests.

```sh
ast-grep run --lang go --pattern 'client.Send(context.Background(), $$$ARGS)' --json ./internal/client.go
ast-grep outline ./internal/client.go
```

Resolve file paths in the assigned worktree. Pass file names as separate arguments and skip empty file lists. If zero matches support an acceptance claim, check the exact query against a known match and a relevant near miss, confirm the intended files were scanned, and distinguish a clean result from a tool or configuration failure. Keep temporary queries and fixtures out of the candidate diff.

## On-demand references

- [Search and scan](references/search-and-scan.md): command selection, JSON output, scope, and diagnostics.
- [Pattern syntax](references/patterns.md): metavariables, language-specific syntax, and parse debugging.
- [Rule authoring](references/rule-authoring.md): YAML, constraints, and relational/composite rules.
- [Rule testing](references/rule-testing.md): positive and negative fixtures, tests, and evidence.
- [Source outline](references/outline.md): compact declaration and dependency navigation.

Read only the applicable reference, not the entire set. Consult [upstream provenance](RESOURCES.md) only when local guidance and installed CLI help are insufficient.

## Build verification

Run the project's documented structural checks as part of its existing verification procedure. For an assignment that adds or modifies Go source, run the [bundled advisory pack](../../rules/go/README.md) on the affected Go files after the final edits as a required verification step. If ast-grep is unavailable or the scan fails, explicitly report incomplete verification; project lint or tests do not substitute for it. Use the assignment's base and candidate to identify those files, including in-scope untracked files in a working-tree candidate. Use rename destinations and omit deletions. Use the default config for advisory checks and the discovery config for explicit inventory questions.

Record the base and candidate or exact working-tree diff reviewed, the command and config, scanned paths, and the result in the existing verification evidence. Include rule IDs and locations for relevant findings. Report unavailable or failed scans separately from completed scans with zero findings. Evaluate matches against the target module's Go version and applicable semantics. Treat bundled findings as advisory and follow project policy for project checks.

## Review

Check that the evidence covers the reviewed candidate and relevant paths. Inspect the source behind actionable findings and cite the rule ID and location. A match in a changed file can predate the change. Use the diff and applicable context before attributing a finding to the candidate.

When read-only tools are available, consume recorded scan results and request a fresh scan through the operator if stale or missing results matter to the review. If an authorized execution tool is available, use it for bounded read-only queries. Report the scan as independently executed only when the reviewer actually ran it.
