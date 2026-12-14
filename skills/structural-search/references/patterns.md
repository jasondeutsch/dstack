# Pattern syntax

An ast-grep pattern is parsed using the selected language grammar. It matches syntax nodes, not text substrings; whitespace and formatting usually do not matter. Use valid syntax appropriate to the desired node. A pattern can match an expression nested inside a larger construct.

## Metavariables

| Syntax | Meaning |
| --- | --- |
| `$NAME` | Match and capture one named AST node |
| `$$NAME` | Match one node, including an unnamed grammar token |
| `$$$ARGS` | Match and capture a sequence of zero or more nodes |
| `$_` or `$_X` | Match one node without capturing it |
| `$$$` | Match a sequence without naming it |

Names begin with an uppercase letter or underscore and use uppercase letters, digits, and underscores. A repeated capturing name requires the same matched syntax; it does not establish semantic equality or symbol identity. A metavariable must occupy a complete node rather than part of an identifier or string.

Examples:

```sh
# Exactly one argument, regardless of formatting.
ast-grep run --lang ts --pattern 'publish($EVENT)' ./src

# Any number of arguments.
ast-grep run --lang ts --pattern 'publish($$$ARGS)' ./src

# Same syntax on both sides of an expression.
ast-grep run --lang ts --pattern '$LEFT === $LEFT' ./src

# Go method-call expression.
ast-grep run --lang go --pattern 'time.Now().Sub($START)' ./internal
```

For the first query, `publish(event)` is a match, but `publish()` and `publish(event, options)` are near misses. A comment containing the text should not be matched as a call. Treat aliases, shadowed names, and differently shaped equivalent expressions as separate cases.

## Parse and debug

If a pattern unexpectedly matches nothing, inspect its parsed tree:

```sh
ast-grep run --lang go --pattern 'time.Now().Sub($START)' --debug-query=ast ./internal/clock.go
```

Use `--debug-query=cst` when punctuation or unnamed tokens matter. Check that the root node is the intended expression, statement, or declaration. When a fragment cannot be parsed correctly on its own, supply surrounding syntax in an object-style rule:

```yaml
rule:
  pattern:
    context: 'func probe() { fmt.Println($VALUE) }'
    selector: call_expression
```

This selects a call node parsed inside a valid Go declaration, rather than requiring the entire declaration to match. Use [rule authoring](rule-authoring.md) for constraints on captures, ancestor/descendant scope, and multiple conditions. Use [rule testing](rule-testing.md) to verify a query before relying on its absence.
