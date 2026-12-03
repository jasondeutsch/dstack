---
name: coding-go-stretchr-testify
description: Write or review Testify assertions, mocks, and suites in Go packages that use github.com/stretchr/testify. Use for failure guards, meaningful expectations, bounded polling, and fixture lifecycle.
license: MIT
---

# Go testing with Testify

Check nearby tests and the Testify version selected by the project before adopting an assertion, mock helper, or suite feature. Follow the local style of package functions or bound assertions and use the existing linter configuration. Use [coding-go-testing](../coding-go-testing/SKILL.md) to decide which application behavior needs coverage.

## Assertions

Use `require` when later checks depend on a prerequisite. A failed read or decode usually makes later assertions misleading. Use `assert` for independent observations that remain meaningful after another assertion fails. Make fatal assertions on the test goroutine. Pass worker results back through a channel or another synchronization mechanism and assert them there.

~~~go
// An application service returns a pointer to a stored order.
got, err := service.GetOrder(ctx, orderID)
require.NoError(t, err)
require.NotNil(t, got)
assert.Equal(t, orderID, got.ID)
assert.Equal(t, StatusShipped, got.Status)
~~~

| Contract | Assertion |
| --- | --- |
| Exact value or ordered result | `Equal(t, expected, actual)`. Compare the fields that the interface promises. |
| Wrapped sentinel or typed error | Use `ErrorIs` for a sentinel or `ErrorAs` with a pointer to the target variable for a type. Check an error string when the wording belongs to the contract. |
| Unordered collection | Use `ElementsMatch` when order is immaterial. Keep an ordered comparison where order is observable. |
| Nil versus explicitly empty | Assert nil, presence, or length explicitly when those states behave differently. `Empty` accepts both nil and zero-length slices. |
| Pointer value or identity | `Equal` compares referenced values. Use `Same` for pointer identity. |
| JSON semantics | Use `JSONEq` when formatting and object key order are incidental. Inspect the relevant fields when presence, representation, or another wire detail matters. |
| Numeric tolerance | Use `InDelta` with a tolerance derived from the requirement. Keep exact comparisons for exact quantities. |

Synchronize in-process work explicitly. When the contract is genuinely eventual and observations cross a boundary, use a bounded wait with meaningful diagnostics. `EventuallyWithT` can report assertions from the last poll when supported by the selected version. Use its collector inside the callback and return after a failed prerequisite before reading the response. Bound each operation the callback invokes.

## Mocks and fakes

Use real implementations for inexpensive local behavior. Choose a small fake or stub when the test needs controlled state or an injected failure. Use `mock.Mock` when an interaction is itself part of the contract, such as delivering an event after a successful operation or suppressing a write after validation fails.

When using Testify mocks, read the [mock reference](references/mock.md) for defining interface doubles, matching arguments, verifying calls, and modeling retries. Pair interaction checks with an application result or state assertion when both matter. Exercise the real adapter when verifying actual SQL, request encoding, routing, or persistence.

## Suites

Use `suite.Suite` where the package already benefits from its lifecycle hooks. For new groups of tests, start with ordinary functions or subtests. An existing suite needs a top-level `TestXxx(t *testing.T)` that calls `suite.Run`. Put mutable per-case state in `SetupTest`, register test-scoped cleanup as resources are acquired, and reserve suite-wide setup for fixtures safe to share. Testify suites do not support parallel tests.

[Resources](RESOURCES.md)
