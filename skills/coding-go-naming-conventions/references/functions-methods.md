# Functions, methods, and options

## Operations and accessors

Choose verbs that communicate the operation at its call site. Distinguish meaningful differences such as parsing, fetching, validating, and persisting. Name a simple accessor `Name()` and a setter `SetName(...)` when the type has a reason to expose one. A name such as `Get` can still be suitable for a lookup or service operation. Use a predicate such as `HasPermission()` when it clarifies a boolean result.

Use the project's established names for variants. A suffix such as `WithContext` or `Context` can distinguish a context-aware variant in an existing API. In a new API where the operation always needs a context, accept `ctx context.Context` without manufacturing variants. A formatting variant such as `Errorf` or `Logf` accepts a format string and its arguments. Reserve `MustParse`-style names for operations that panic on failure. If a mutating and a copying operation coexist, use the convention that makes their difference clear at the call site.

## Constructors and named results

Use `New` when the package and its primary type make the return value obvious, such as `token.New` in a package centered on one constructible type. Use `NewRequest` or `NewDecoder` when callers need to distinguish constructors. Use names such as `Open` and `Parse` when acquiring a resource or interpreting input is the meaningful operation. A type with a useful zero value may be usable directly.

Name result values when they clarify roles that types alone cannot distinguish, such as `(written, remaining int)`. Prefer explicit returns in functions with several paths. Named results can clarify an API without requiring a bare return.

## Functional options

When a package already uses functional options or needs an extensible constructor with sensible defaults, use `Option` and consistent `With` names. State what each option changes and define how conflicting options behave. Keep a short, fixed set of required values as ordinary constructor parameters.

~~~go
type Client struct {
    timeout time.Duration
}

type Option func(*Client)

func WithTimeout(timeout time.Duration) Option {
    return func(c *Client) {
        c.timeout = timeout
    }
}

func New(options ...Option) *Client {
    c := &Client{timeout: 5 * time.Second}
    for _, option := range options {
        option(c)
    }
    return c
}
~~~
