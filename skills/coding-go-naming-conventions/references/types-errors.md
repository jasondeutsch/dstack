# Types, constants, enums, and errors

## Interfaces and structs

For a single-method interface, use a recognizable role name such as `Reader`, `Closer`, or `Stringer` when it reads naturally. For several methods, choose a domain role such as `TokenStore` or compose established interfaces where useful. Use canonical names such as `Read`, `String`, and `ServeHTTP` when the signature and meaning match the recognized contract. An unrelated operation should have a name that explains its own behavior.

Name structs for the entity, role, or value they represent, such as `Server` or `Request`. Suffixes such as `Data` or `Struct` rarely help. Read exported type and field names at actual call sites, including selectors such as `token.Parser`.

## Constants and enums

Use MixedCaps and name constants for their role. `MaxRetries` explains why a number exists and remains accurate when the value changes. Use a type prefix on enum members when it prevents collisions or makes call sites clearer, such as `StatusPending` and `StatusComplete`.

Choose the zero value deliberately. Use `StatusUnknown` at zero when an unset status must be distinguishable from valid values. A meaningful default can occupy zero when an uninitialized value should have that behavior. Treat existing serialized or persisted numbers as compatibility constraints before reordering an `iota` block.

## Errors

Use `ErrNotFound` for a sentinel variable and `PathError` for a structured error type. Use a lowercase phrase without terminal punctuation for ordinary error text. Preserve conventional capitalization where an acronym or proper name needs it. Add package or operation context when it helps the caller locate the failure.

Prefer an operation-specific wrapper such as `fmt.Errorf("open config: %w", err)` when exposing the wrapped cause is appropriate. Keep a sentinel's name and message stable when callers rely on them. Use `errors.Is` or `errors.As` for error contracts based on identity or type.
