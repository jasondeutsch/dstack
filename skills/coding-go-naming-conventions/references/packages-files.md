# Packages, files, and imports

## Packages and directories

Prefer a short, lowercase package name that identifies a cohesive purpose. Use a single readable word without underscores or MixedCaps. Digits can be useful in established names such as `oauth2`. Prefer singular names for a single abstraction, while keeping established names such as `errors` and `strings`. When reaching for `util`, `helper`, or `common`, first check whether the code belongs with an existing purpose-specific package.

Read the package and exported name together. `token.Parse`, `http.Client`, and `json.Decoder` are clear at call sites. The last meaningful part of the import path usually matches the package name. Repository names, version suffixes such as `/v5`, external test packages such as `token_test`, and established layouts can differ. Avoid renaming a directory solely to normalize its spelling when the import path is in use.

| Directory | Meaning |
| --- | --- |
| `cmd/api/` | Common location for a command entry point using `package main`. The name `cmd` is a convention. |
| `internal/auth/` | Go restricts imports to code within the tree rooted at the parent of `internal`. |
| `testdata/` | The Go command ignores this directory during package discovery. Tests can read fixtures from it. |
| `vendor/` | Dependency source used by Go's vendoring mechanism. Follow the project's generation workflow. |

## Filenames

Follow the surrounding layout. Lowercase filenames with underscores between words are a readable default, such as `request_parser.go` and `request_parser_test.go`. Check for special suffixes before renaming. Files ending in `_test.go` participate in test builds. Recognized suffixes such as `_linux.go`, `_amd64.go`, and `_linux_amd64.go` affect platform selection, including when they occur before `_test`. A filename rename can change the set of files Go compiles.

## Import aliases

Use the declared package name by default. Alias an import to resolve a real conflict or follow an established convention that makes the use clear. For example, `mrand` distinguishes `math/rand` when `crypto/rand` is also imported. Avoid aliases such as `f` for `fmt`. Check other imports in the same file before choosing an alias.
