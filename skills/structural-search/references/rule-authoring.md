# Rule authoring

Use a YAML rule when a single syntax pattern cannot express the question. For an ad hoc search, store the rule in disposable scratch outside the candidate diff and run `ast-grep scan --rule "$RULE_FILE" --json=compact <paths>`. For existing project rules, use the project's configured scan and do not change its policy without authorization.

## Rule structure

A standalone rule needs a unique `id`, a `language`, and a `rule` object. Supply `severity` and `message` for diagnostic scans. Other common top-level fields are:

- `constraints`: additional rules keyed by a captured single-node metavariable name (without its dollar prefix).
- `utils`: reusable rule objects referenced by `matches`.
- `files` and `ignores`: rule-level path filters.
- `note`, `url`, `metadata`: additional context and provenance.
- `fix`, `transform`, `rewriters`: rewrite support; omitted from advisory/query-only rules.

Example: find one-argument numeric debug calls within a TypeScript function declaration.

```yaml
id: numeric-debug-in-function
language: TypeScript
severity: warning
message: Inspect the numeric debug call.
rule:
  all:
    - pattern: debug($VALUE)
    - inside:
        kind: function_declaration
        stopBy: end
constraints:
  VALUE:
    kind: number
```

This query targets syntax; it is not proof of the function's resolved identity, runtime execution, or a defect.

## Matching building blocks

| Rule key | Use |
| --- | --- |
| `pattern` | Code-shaped match; see [metavariables](patterns.md) |
| `kind` | Specific Tree-sitter node type |
| `regex` | Regular expression evaluated against the node's text; pair with a positive syntax matcher |
| `inside` / `has` | Restrict a match by ancestor or descendant |
| `precedes` / `follows` | Restrict a match by sibling order |
| `all` / `any` / `not` | Combine conditions on the matched target |
| `matches` | Apply a named reusable rule |

Include at least one positive node-type or syntax condition; a broad negative or regex-only predicate may be rejected or overly broad. Use `all` when the order in which captures become available matters. Constraints are evaluated after the main match and apply to single-node captures, not `$$$ARGS` sequences.

Relational predicates default to `stopBy: neighbor`. Set `stopBy: end` for a broader ancestor, descendant, or sibling search. To stop at a particular syntactic boundary (for example a nested function), use a rule object as the stopping condition. Such a boundary is inclusive. `inside` and `has` also accept a grammar field name to restrict the relationship to that field; a field name is not a node kind.

Before treating a rule as evidence, use [rule testing](rule-testing.md). For Go-specific checks, prefer the existing [advisory pack](../../../rules/go/README.md) instead of creating duplicate rules.
