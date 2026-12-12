# Claude Code support — remaining work

The plugin, shared operator controller, native stage agents, Linear execution backend, and native MLflow export are implemented. The existing disposable fixtures exercise the CLI, operator stage dispatch, read-only review, trace export, and Linear result validation. They do not establish live-model or production-service correctness.

## P0 — Validate the existing integration

### CC-01: Authenticated SDLC smoke test

- Exercise spec, plan, build, and independent review with a real authenticated Claude model in a disposable project.
- Verify the operator stops after one stage, respects pending approvals and plan mode, and uses the correct worktree and permissions.
- Check skill discovery, linked guidance, structural-search usage, and verification evidence.
- Acceptance: recorded task and candidate evidence demonstrate a complete approved SDLC, with no unauthorized stage or edits during review.

### CC-02: Cross-harness task continuity

- Start a task in Pi; resume it in Claude, then resume in Pi again using the existing task record.
- Exercise an approved plan, an uncommitted candidate, and a recorded branch mismatch.
- Acceptance: both harnesses reconcile the same workspace, decisions, base and candidate state; stale or mismatched state blocks execution without losing progress.

### CC-03: MLflow trace correlation

- Run a parent session, controller intake and stage sessions, and native delegated subagents against the shared MLflow server.
- Inspect actual spans, token usage, session identifiers, repository/branch experiment routing, and content settings.
- Determine whether native Claude telemetry can correlate controller sessions and parent/subagent activity; add explicit correlation metadata only where native tracing is insufficient.
- Acceptance: related runs are discoverable in one experiment, with usable session and delegation correlation, no duplicate exports, and detailed content disabled by default.

### CC-04: End-to-end Linear delivery

- Configure a controlled Linear route with `harness: claude` and use a disposable GitHub repository.
- Verify eligibility, worktree ownership, structured delivery results, independent review, candidate checks, draft PR publication, and issue updates.
- Exercise failure, cancellation, and resume; ensure invalid or blocked results do not publish.
- Acceptance: one explicitly authorized issue produces one reviewed candidate and one draft PR; recovery does not duplicate publication or lose evidence.

## P1 — Parallel execution (after P0)

### CC-05: Swarm

- Reuse the [swarm contract](../skills/swarm/SKILL.md) instead of creating a Claude-specific engineering methodology.
- Design a Claude execution adapter for bounded parallel assignments, isolated writer worktrees, exact base state, cancellation, timeouts, and structured result collection.
- Verify integration order, overlap/conflict detection, evidence retention, and final verification.
- Acceptance: complementary tasks run concurrently within their assigned scope; the parent reconciles candidates and verifies the integrated result before further delivery.

### CC-06: Arena

- Reuse the [arena contract](../skills/arena/SKILL.md) and the execution primitives validated for swarm.
- Launch candidates from the same base and acceptance criteria; support configurable model selection where the harness permits it.
- Establish independent evaluation, comparable evidence and explicit candidate selection; preserve rejected candidates until the retention policy permits cleanup.
- Acceptance: competing candidates cannot interfere with each other, the evaluator applies common criteria, and only the selected candidate is eligible for integration.

Swarm and arena implementation remain deferred until the baseline integration is validated.
