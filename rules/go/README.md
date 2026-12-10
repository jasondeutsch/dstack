# Go ast-grep rules

The default config loads 14 advisory checks for suspicious Go syntax and standard-library idioms. The discovery config loads three inventory queries for test-named functions, one-argument `fmt.Println` calls, and imports in the catalog's example JWT package family.

Run from the target worktree with ast-grep on PATH. Set `DSTACK_DIR` to the dstack package directory and supply the Go files in scope.

```sh
ast-grep scan --config "$DSTACK_DIR/rules/go/sgconfig.yml" --json internal/server.go internal/server_test.go
ast-grep scan --config "$DSTACK_DIR/rules/go/sgconfig.discovery.yml" --json internal/server_test.go
```

Each rule links to its catalog example. Version-dependent messages state the minimum Go version. Use the target module's Go version, applicable build constraints, and symbol resolution when evaluating a finding. These rules report suggestions for review. The pack defines no automatic rewrites or build and review hooks.

The structural patterns are adapted from the [ast-grep Go catalog](https://ast-grep.github.io/catalog/go/). The [reviewed catalog index](https://github.com/ast-grep/ast-grep.github.io/blob/f81d8d3d76e63ee4cdeacf4c025fa5bd8644bc3c/website/catalog/go/index.md) and its linked examples include contributor credits. The upstream license is reproduced in [LICENSE.ast-grep](LICENSE.ast-grep).
