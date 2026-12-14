# Structural search resources

## Local reference index

These task-focused reference files are the default source for operational guidance. Load only the relevant file; do not fetch upstream documentation for routine searches or scans.

| Need | Local reference |
| --- | --- |
| Select a command, scan paths, interpret output and exit status | [Search and scan](references/search-and-scan.md) |
| Construct and debug syntax patterns | [Pattern syntax](references/patterns.md) |
| Build YAML rules, constraints and structural relationships | [Rule authoring](references/rule-authoring.md) |
| Verify matches, near misses, and reusable rule tests | [Rule testing and evidence](references/rule-testing.md) |
| Navigate declarations and imports | [Source outline](references/outline.md) |

## Upstream provenance and exceptional lookups

The local references are dstack-authored summaries and examples based on the following upstream documentation. Search, scan, rule-test, and outline examples were exercised with ast-grep 0.51.4 in a disposable workspace. Fetch a relevant source only when local guidance and installed CLI help cannot resolve a version-specific, unsupported, or advanced question.

- [Using ast-grep with AI tools](https://ast-grep.github.io/advanced/prompting)
- [Command-line run](https://ast-grep.github.io/reference/cli/run.html) and [scan](https://ast-grep.github.io/reference/cli/scan.html)
- [Pattern syntax](https://ast-grep.github.io/guide/pattern-syntax)
- [Rule configuration](https://ast-grep.github.io/reference/yaml) and [rule objects](https://ast-grep.github.io/reference/rule)
- [Rule tests](https://ast-grep.github.io/guide/test-rule)
- [Code outline](https://ast-grep.github.io/guide/outline-code)
- [Upstream agent skills at the reviewed revision](https://github.com/ast-grep/agent-skill/tree/eeaf83b410a230308f611dccdb8c701c1c667e20/ast-grep/skills)
- [Bundled Go rules, source attribution, and license](../../rules/go/README.md)
