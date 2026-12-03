# Variables, parameters, booleans, and receivers

## Name by role and scope

Use familiar short names where their meaning is immediate, such as `i` for a loop index, `n` for a count, `ctx` for a context, and `err` for an error. Use more specific names when a value crosses branches, appears in multiple operations, or is stored at package scope. For example, `remainingAttempts` is clearer than `n` when retry policy is involved.

Name the concept without encoding the container or primitive type. Prefer `users` over `userSlice` and `timeout` over `timeoutInt`. Keep a stable distinction between domain concepts such as user, account, and principal. Parameter names should distinguish inputs of similar types and clarify units when the type leaves them implicit, such as `offsetBytes` or `start, end int`.

## Booleans

Make the true case obvious. Use predicates such as `hasPermission`, `canRetry`, and `IsReady()` when the prefix explains the relationship. Short, self-explanatory names such as `ok` and `enabled` work when the context is clear. Prefer positive polarity so callers can read a condition without mentally resolving two negations.

## Receivers and initialisms

Choose a short receiver name derived from the type, such as `s` for `Server` or `db` for `DB`. Use the same receiver name throughout that type's methods. A name such as `self` conveys less than an abbreviation tied to the type.

Keep an initialism as a unit. Use lowercase at the start of an unexported identifier and uppercase in exported or later positions, as in `httpClient`, `HTTPClient`, `parseURL`, and `userID`. Preserve conventional spelling for names with fixed branding or external compatibility requirements.
