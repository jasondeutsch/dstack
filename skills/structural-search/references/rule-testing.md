# Rule testing and evidence

When creating or refining a query, test its assumptions before using it to verify a candidate. Keep any ad hoc code, YAML, and test artifacts in disposable scratch. Do not create a dstack repository test suite for a one-off query or modify a target project's persistent test configuration without authorization.

## Quick fixture

Create a small file with a known positive and relevant near misses, using the language and structure of the intended query. Run the exact pattern or rule against it. Check the match count and matched locations, then use the same command configuration on the assigned files. Include a no-match fixture or near miss separately when testing a zero-match acceptance criterion.

For the rule in [rule authoring](rule-authoring.md):

```ts
function probe() {
  debug(42);           // match
  debug("message");    // no match: different kind
  debug(42, options);  // no match: different argument count
}
debug(42);             // no match: outside a function declaration
```

Use `ast-grep run --debug-query=ast` for parsing problems and `ast-grep scan --inspect entity` for unexpected file/rule filtering. If a pattern matches the wrong node, narrow the syntax kind, add context, or constrain a relationship and rerun both positive and negative cases.

## Reusable rule tests

When maintaining a project's reusable ast-grep rules, use its built-in test runner. A disposable example layout:

```text
scratch/
  sgconfig.yml
  rules/
    numeric-debug-in-function.yml
  rule-tests/
    numeric-debug-in-function-test.yml
```

`sgconfig.yml`:

```yaml
ruleDirs:
  - rules
testConfigs:
  - testDir: rule-tests
```

The rule test references the rule ID:

```yaml
id: numeric-debug-in-function
valid:
  - 'debug(42);'
  - 'function probe() { debug("message"); }'
  - 'function probe() { debug(42, options); }'
invalid:
  - 'function probe() { debug(42); }'
  - 'function probe() { if (enabled) { debug(42); } }'
```

Run from the directory containing the config:

```sh
ast-grep test --skip-snapshot-tests
```

Here, valid cases must yield no match and invalid cases must be reported. Once a rule is stable, normal snapshot tests can verify the exact diagnostic span and message; inspect any snapshot updates before accepting them. Do not update snapshots to conceal a regression.

## Evidence checklist

Record the precise pattern/rule revision, CLI version, effective configuration, known-positive and near-miss results, candidate/base and paths, match count, locations, and errors or skipped files. A missing tool, invalid rule, unreadable path, or unsupported grammar is an evidence gap, not a clean result. Rule matches in changed files require source and diff inspection before attributing them to a change.
