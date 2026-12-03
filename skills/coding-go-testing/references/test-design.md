# Test design and evidence

## Choose behavior worth testing

For a proposed test, identify the input or event, the observable result, the regression that would change it, and any existing check that already proves it. Add the smallest missing case. A test name should describe what the caller, worker, or downstream system can observe.

| Risk | Useful evidence |
| --- | --- |
| Logic or error mapping | Call the function through a stable interface and assert the outcome a caller relies on. Cover a meaningful failure or boundary with different behavior. |
| HTTP decoding, routing, or middleware | Exercise the actual handler or router with `httptest` and assert the relevant status, body, or application side effect. Use the router when wiring is the risk. |
| SQL, migrations, transactions, or persisted state | Use the established integration fixture and the real adapter. Assert persisted state, rollback, or the error exposed to the caller. |
| Concurrency or cancellation | Coordinate the operations so the relevant sequence occurs. Assert an application invariant, cancellation result, or worker exit. |

Test the application contract at the boundary that owns it. For a PATCH field where `null` preserves the existing value and an empty array clears it, seed a nonempty value so both cases can be distinguished. If decoding owns the distinction, cover that decoding behavior. Add a storage assertion when the mapping to persisted state is also at risk. A lower-layer assertion on a mock return alone gives no evidence about the actual query or route.

For a database-backed concurrency contract, choose an interleaving that could lose an update or leave partial state. Drive the real application operations through separate connections or transactions when the scenario requires them and assert the final state. A standalone demonstration that PostgreSQL acquires a lock leaves the application's query and transaction wiring unexercised. When possible, confirm the test would fail if that wiring regressed.

Use named table cases when they make differences readable; a single clear test need not become a table. Follow the project's existing organization and integration-test selection. Do not impose build tags, test-file ordering, or a new framework without a task-specific reason.

## Make failures real and reproducible

Ensure assertions actually check the important result. Watch for discarded errors, conditional early returns that skip assertions, tautologies, incorrect mock configuration, or tests asserting only that execution did not panic.

Guard prerequisites before reading dependent values. Register cleanup as resources are acquired so it still runs on early failure. Return results from worker goroutines to the test goroutine for assertions. When the project uses Testify, see [assertions and failure behavior](../../coding-go-stretchr-testify/SKILL.md#assertions).

Use temporary directories, controlled clocks or randomness where useful, and isolated fixtures. Avoid arbitrary sleeps as synchronization. Run tests in parallel only when their fixtures, environment changes, and resources support it. Do not rely on execution order or reuse shared mutable state accidentally.

## Assess verification honestly

Start with the relevant package or behavior, then run agreed broader checks when justified. `go test -count=1` can request a fresh test execution when cached success would not answer the review question. Test selection, build tags, working directory, and environment may determine whether the intended code was exercised.

For concurrency changes, consider race detection and cancellation or shutdown scenarios. A passing race run only covers paths executed during that run. Fuzzing is useful for parsers or complex input spaces when its runtime is bounded and the environment permits it. Neither race detection nor fuzzing is a mandatory ritual for every change.

For performance claims, ask for a relevant workload, baseline, and measurement rather than accepting intuition. Do not add a benchmark suite when the task does not make a performance claim.

Record failing output before diagnosing it. A missing service, network restriction, incompatible linter, or unsupported toolchain is different from a product assertion failure. Do not skip the failure, install a new toolchain, or weaken a check merely to report success.

Reviewers can use an isolated scratch copy for focused experiments when needed; leave submitted source and tests unchanged. Record modifications made to that copy and do not present the experiment as an unmodified project test run. Avoid tests with destructive or external effects unless explicitly authorized.
