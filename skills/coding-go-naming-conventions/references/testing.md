# Test naming

Use `TestXxx(t *testing.T)` for regular tests. The name must start with `Test`, and the next character, if any, must not be a lowercase letter. Use names that identify the behavior, such as `TestParseToken_RejectsExpiredToken`. An underscore can separate the subject, method, or case where that is the project's style.

For `t.Run` names, use short, descriptive phrases such as `"expired token"` or `"missing id"`. Lowercase is a useful default for these labels. Use table fields that explain the stimulus and result, such as `rawToken` and `wantErr`. Follow local choices such as `expected` when they already work. Add new cases for distinct behavior.

~~~go
tests := []struct {
    name    string
    input   string
    wantErr bool
}{
    {name: "valid token", input: validToken},
    {name: "expired token", input: expiredToken, wantErr: true},
}
~~~

Use names such as `mustParseURL` for helpers that stop on failure according to the package's convention. A helper taking `*testing.T` should call `t.Helper()` so failure locations point to its caller. Use a plain name such as `loadFixture` when the helper returns an error for the caller to handle.
