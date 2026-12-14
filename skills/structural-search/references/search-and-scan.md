# Search and scan

Use the installed ast-grep CLI in the assigned worktree. Confirm its version and supported options locally with `ast-grep --version`, `ast-grep run --help`, or `ast-grep scan --help` only when needed. Do not install or upgrade the binary without applicable authorization.

| Question | Command |
| --- | --- |
| Where is a literal string? | `rg` |
| Where does a syntactic expression occur? | `ast-grep run --pattern` |
| Where do nodes of a particular AST kind occur? | `ast-grep run --kind` |
| Where does a combination of syntax and structural relationships occur? | `ast-grep scan --rule` |
| Do project-defined rules find problems? | `ast-grep scan --config` |
| Which declarations or dependencies are in a file? | [Outline](outline.md) |
| Which declaration does a symbol resolve to? | Language server, compiler, or type-aware tooling |

Examples (replace paths and patterns with the task's inputs):

```sh
ast-grep run --lang go --pattern 'time.Now().Sub($START)' --json ./internal/clock.go
ast-grep run --lang ts --kind function_declaration --json=compact ./src/api.ts
ast-grep scan --rule "$RULE_FILE" --json=compact ./src/api.ts
ast-grep scan --config "$DSTACK_DIR/rules/go/sgconfig.yml" --json=compact ./internal/clock.go
```

Use single quotes for patterns so the shell does not expand metavariables. Pass each path separately, including paths with spaces; an empty path list must not become a whole-worktree search. Use matching language and file extensions (TSX and TypeScript are distinct grammars). Respect ignore rules; investigate skipped intended files instead of blindly disabling ignores.

Choose compact JSON when feeding matches to another tool; `--json=stream` emits one JSON object per line. Keep the relevant file, range, rule ID, and captured syntax. Inspect only the necessary source ranges after identifying candidates.

For unexpected scope or zero matches, add `--inspect summary` to the query or `--inspect entity` to investigate individual files and rules, when supported. Inspect stderr as well as JSON output.

A successful `run` returns 0 for matches and normally 1 for no matches. A scan with warnings can return 0 despite findings; error-severity findings can make it return 1. Do not infer a clean scan from exit status alone. Check diagnostics, requested/scanned scope, and parsed output before recording evidence. Validate a query against a known positive and near miss when absence is consequential.

Do not use `--rewrite`, `--update-all`, interactive fixes, or rules that apply fixes during read-only work. For more complex queries, load [pattern syntax](patterns.md) or [rule authoring](rule-authoring.md) as needed.
