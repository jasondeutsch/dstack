# Source outline

Use `ast-grep outline` to locate declarations, relevant source ranges, and imports before reading large files. This command became available as an experimental feature in ast-grep 0.44.0; check the installed CLI if it is unavailable or its options differ. Use structural search or ordinary source reads as a fallback.

```sh
# Compact local file structure.
ast-grep outline ./internal/server.go

# Public or exported declarations in a subtree.
ast-grep outline ./src --items exports --view names

# Imported dependencies.
ast-grep outline ./src/api.ts --items imports --view signatures

# More detail within one file.
ast-grep outline ./src/api.ts --items structure --view expanded
```

Choose the smallest useful output:

| Option | Use |
| --- | --- |
| `--items structure` | Local declarations |
| `--items exports` | Syntax indicating public/exported declarations |
| `--items imports` | Imports and dependency references |
| `--items all` | All supported top-level entries |
| `--view names` | Names grouped by kind |
| `--view signatures` | Declaration signatures and source locations |
| `--view digest` | Compact direct-member summary |
| `--view expanded` | Detailed direct-member signatures |

A file defaults to a local structure/digest view; a directory typically defaults to exported names. Specify options when combining file and directory paths or needing private declarations. Supported languages and visibility extraction vary by version.

Follow source locations with a targeted read of the declarations and relevant bodies. Outline does not resolve symbols, track reexports across files, build a call graph, or prove behavioral relationships. Use type-aware tooling or inspect the implementation when those questions matter.
