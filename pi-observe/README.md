# Pi Observe

Pi Observe records how a Pi session uses tools, models, skills, and context. It works with plain Pi. Dstack and other skill packs can run alongside it. Installing the observer enables capture for the Pi sessions that load it.

| Component | Responsibility | Requirements |
| --- | --- | --- |
| [Pi extension](pi-observe-extension/) | Subscribes to native Pi hooks and writes private, versioned JSONL journals. | Pi 1.7.0 baseline |
| [Pi Observe CLI](pi-observe-cli/) | Discovers journals, checkpoints records in SQLite, and provides a live terminal view and offline reports. | macOS or Linux. Building requires Rust 1.88 or newer and a C toolchain for bundled SQLite. |

The two components install and run independently. Their shared runtime interface is the journal directory. Pi can finish before the Rust application starts. The reader can run on copied journals or synthetic fixtures without loading Pi.

## Quick start

### 1. Install the Pi extension

From the dstack checkout root, register the local extension with Pi once.

```sh
pi install "$PWD/pi-observe/pi-observe-extension"
```

Start a fresh `pi` session from your project as usual. Capture begins automatically. Run `pi list` to confirm the extension is registered. Pi loads it from the checkout path recorded at install time. If you registered the former `pi-extension` directory, remove that entry with `pi remove "$PWD/pi-observe/pi-extension"` before installing the renamed package.

### 2. Install and open the viewer

From the dstack checkout root, use Rust 1.88 or later to install the viewer.

```sh
cargo install --locked --path ./pi-observe/pi-observe-cli
pi-observe live
```

Both components use `~/.pi-observe` automatically. The viewer opens to the Sessions list and updates as Pi sessions appear.

### Optional setup

To try the extension for one session, point `pi -e` at the `pi-observe/pi-observe-extension` directory in your checkout. To remove a persistent registration, run `pi remove "$PWD/pi-observe/pi-observe-extension"` from the checkout root.

For a custom journal directory, set `PI_OBSERVE_ROOT` to the same absolute path for both components, or use `--root PATH` on the viewer to open a specific journal. If you have earlier journals under `~/.local/state/pi-observe` or `$XDG_STATE_HOME/pi-observe`, open that directory with `pi-observe --root PATH live`.

The journal root and its data directories must be private. Pi Observe creates missing directories with mode `0700` and files with mode `0600`.

## CLI and live view

```sh
pi-observe tasks
pi-observe live
pi-observe live --task example:ENG-123
pi-observe report --session SESSION_ID --format json
pi-observe report --run RUN_ID --format html --output ./run.html
mkdir -p ./reports
pi-observe report --task example:ENG-123 --format both --output-dir ./reports
pi-observe doctor
pi-observe rebuild
```

Reports and the live view accept one of `--task`, `--session`, `--run`, or `--workspace`. A workspace ID is an opaque identifier for a working directory. Different worktrees or subdirectories can have different IDs. Use the workspace ID in a JSON report to scope another command.

Run `pi-observe live` to browse current and historical Pi sessions in the journal root, including idle sessions with no runs yet. Wide terminals show **Sessions** beside session details. At 80×24 the viewer shows the session picker or the selected detail view. Rows show the workspace, Git branch or detached commit, linked worktree, status, and last observed activity when available. The highlighted session stays selected as newer sessions appear.

- **↑/↓** or **j/k** move the highlight. **Enter** opens the highlighted session or task. **Tab** switches focus, and **s**, **8**, or **Esc** returns to Sessions.
- **n/p** switch to the next or previous session. **a** restores all-session scope.
- **1–7** open the numbered views in order. **1** Overview, **2** Context, **3** Tools, **4** Events, **5** Skills, **6** Diagnostics, and **7** Tasks.
- **f** opens failed tool calls. In Tools, **Enter** inspects the selected call and **x** switches between calls and aggregate tool stats. **i** opens the Pi session's working directory and transcript location.
- **Space** pauses the displayed snapshot while ingestion continues. **e/E** export HTML or JSON for the current scope. **?** opens keyboard help, and **q** or **Ctrl+C** exits the viewer.

HTML works offline and includes numeric context data alongside the chart. HTML and JSON generated using `--format both` share one report snapshot. Each file is published atomically. Existing files are preserved unless the CLI receives `--force`. Two-file export publishes each file separately. Reports include a capture watermark, coverage counts, and incomplete-run and ingestion diagnostics.

### Compare context between requests

Select a session in the viewer, then press **2** to open **Context**. A sparkline shows recent estimated context size. Move through the request table to see token deltas, compaction markers, and tool result changes. Press **Enter** to inspect the selected request and response. Press **x** to switch between request history and cumulative tool result exposure. Press **e** for HTML or **E** for JSON to export the current session.

The comparison lists Pi tool results that entered, left, or changed between adjacent observations. It shows the estimated token change, the number of retained results, and whether Pi reported compaction between the two requests. A removal after compaction describes the observed transcript change. The tool result ledger counts requests that included each result and sums its estimated token exposure. The HTML links changes to the ledger and links to the original tool call when that call was captured in the report's scope.

Comparisons stay within an observed Pi session lineage and reset after session tree navigation or a producer restart. They require adjacent snapshots in the selected scope with matching capture stage, estimator, provider, and model. Older captures, snapshot gaps, truncated snapshots, and incomplete identities display their own coverage states. A result can still contribute to observed exposure in a partial snapshot. A retained result was present in both snapshots with no measured change. Content comparison is available for text-only results up to 256 KiB.

Result identities and comparison fingerprints are keyed hashes. File paths, tool arguments, and tool result text remain outside the journal. The new snapshot fields are additive to journal v1. If an older reader ingested journals from the updated extension, run `pi-observe rebuild` to recover the added fields from the original journals.

### Inspect a tool failure or request

Press **f**, select a failed call, then press **Enter**. The inspector shows the tool's recorded result or error text, the requested arguments, nearby messages, saved system text, and timing metadata. In **Context**, **Enter** opens the recorded assistant response and saved conversation for the selected request. Use **←/→** or **Tab** to switch inspector sections.

The inspector reads Pi's saved local transcript on demand, by default from `~/.pi/agent/sessions`. It also honors `PI_CODING_AGENT_DIR` and `PI_CODING_AGENT_SESSION_DIR`. Transcript text and absolute paths from the inspector stay out of Pi Observe's journals and exports. The Context section is a bounded excerpt of Pi's saved branch. Provider wire payloads and calls that Pi did not save are unavailable.

Workspace labels and Git branch or worktree details are recorded by the updated extension. Earlier sessions can still show their saved working directory through **i** when the native transcript is available.

## Identity and optional metadata

By default, each Pi agent lifecycle gets a fresh run ID and an execution group with the same ID. Several runs can share a Pi session, including later prompts and resumptions. A Pi run ending establishes execution status. Engineering completion, test acceptance, and review outcomes require separate workflow evidence.

A launcher can set these optional values before starting Pi:

| Variable | Meaning |
| --- | --- |
| `PI_OBSERVE_ROOT` | Override the default journal directory, `~/.pi-observe`. |
| `PI_OBSERVE_DISABLED=1` | Disable this observer instance at extension load. |
| `PI_OBSERVE_FSYNC=1` | Sync the journal file after each write batch. This increases storage work. |
| `PI_OBSERVE_TASK_NAMESPACE` and `PI_OBSERVE_TASK_ID` | Group roots under a stable external ID such as `example:ENG-123`. Set both. |
| `PI_OBSERVE_PHASE` | Explicit stage label for the run. |
| `PI_OBSERVE_PI_SUBAGENTS=1` | Enable the optional pi-subagents metadata adapter. |

A trusted, already-loaded Pi extension can supply equivalent metadata before the next native run starts. Use the current session ID, set before the observer handles the run's `agent_start` event.

```ts
pi.events.emit("pi-observe:metadata:v1", {
  session_id: ctx.sessionManager.getSessionId(),
  namespace: "example",
  task_id: "ENG-123",
  phase: "review",
  // Optional exact links provided by a launcher:
  // parent_run_id: "...",
  // delegation_id: "...",
});
```

This metadata applies to subsequent runs in the session until replaced or the session unloads. Emit a session-only object to restore launcher defaults. IDs accept ASCII letters, digits, underscores, dots, hyphens, and colons, start with a letter or digit, and are at most 128 characters. Use a namespace without a colon. Supply opaque identifiers suitable for inclusion in a report. Prompt text is excluded from task attribution.

A trusted integration can report an explicit outcome while a run is active by emitting `pi-observe:outcome:v1` with its `session_id`, a bounded `kind` such as `tests`, a `status` of `passed`, `failed`, `accepted`, `rejected`, or `unknown`, and optional numeric `passed` and `failed` counts. Those outcomes appear in both report formats. This is optional input from existing software.

### Optional pi-subagents integration

The adapter targets local native Pi children under **pi-subagents 0.90.0**. Enable it in the parent and let the child inherit the same journal root. Add the observer explicitly to profiles that should emit child telemetry. Foreground profiles need this because their sessions do not load ambient extensions.

```yaml
subagentOnlyExtensions:
  - /absolute/path/to/pi-observe/pi-observe-extension/index.ts
```

The adapter reads allowlisted fields from structured tool or slash-command results and from bounded reads of detached-launch status files. The reader links a child when the captured file fingerprint identifies exactly one observed run and the launcher evidence identifies one parent. The original task ID stays in `captured_task_id`; projected attribution can inherit the linked parent's task. A direct native command can launch a child from a parent session while that session has no parent model run.

A parent that exits before a detached status link becomes available can leave the child unlinked. Ambiguous retained or resumed sessions stay unresolved. External CLI runners, remote placements, and children that omit the observer contribute no native child telemetry. The adapter uses ordinary profile loading so it neither requires instrumentation for every runner nor gates launches on storage health.

## What the measurements mean

| Measurement | Evidence and limits |
| --- | --- |
| Requests and usage | Logical request counts come from Pi's model-context hook. Usage comes from finalized assistant messages joined to those requests. Input combines Pi's uncached, cache-read, and cache-write counts once. Estimated catalog cost and provider-reported billed cost have separate fields. Transport attempts remain unmeasured. |
| Tool timings and outcomes | Duration comes from Pi's monotonic `execute()` timing where provided. Calls that never executed form their own category. A harness error and a structured shell exit outcome are separate fields. Policy rejection versus invalid arguments can be unavailable. Exposure sums observed context occurrences attributed to the originating run and tool call when available. |
| Context | Each snapshot measures the latest transcript stage available to this implementation. Text size uses UTF-8 bytes divided by four, rounded up per occurrence. Opaque blocks and truncation are visible. Later extension transforms, stateful provider continuations, provider formatting, and provider-internal context can differ from these estimates. |
| Skills | Catalog listing, native selection marker, successful catalog-matched read, and context inclusion provide separate evidence. Shell-mediated and custom-tool reads can be invisible. Inclusion and repeated exposure describe observed text, while adherence requires independent verification. |
| Compaction | Native start, success, and failure events record trigger, duration, and optional Pi usage. Manual compaction can belong to a session without an active run. |
| Reliability | An observed end is required for an ended run. Open runs become stale when their producer has made no observations for twenty seconds. Sequence gaps, rejected records, unresolved links, and partial final lines appear in diagnostics. Loss counters and sequence gaps can describe the same loss. |

## Journal format and operations

```text
<root>/
  fingerprint.key
  producers/<producer-id>/
    manifest.json
    events-000001.jsonl
    events-000002.jsonl
  consumer/
    analytics.sqlite
    analytics.sqlite-wal
    analytics.sqlite-shm
```

A producer is one observer instance bound to a Pi session runtime. A process can host several independent producers, each with exclusive use of its own files. The manifest is published by rename. Events are UTF-8 objects terminated by a newline. The v1 envelope carries `schema_version`, `event_id`, `producer_id`, `sequence`, `occurred_at` in UTC, `monotonic_ms`, `type`, nullable `session_id`, `run_id`, `turn_id`, `task_id`, `phase`, and an event-specific `payload`. Heartbeat and producer events can omit scope fields.

| Event family | Representative payload fields |
| --- | --- |
| `producer.*` | Lifecycle and heartbeat markers. `producer.loss` carries the number of dropped observations. |
| `session.*`, `run.*`, `turn.*` | Workspace labels and fingerprints, Git branch and worktree metadata, attribution source, reported model and capacity, turn index, monotonic run duration. |
| `model.request`, `model.provider_boundary`, `model.usage` | Logical request ID, capture stage, model and provider identifiers, stop reason, normalized numeric usage. |
| `tool.requested`, `tool.finished` | Call and parent-call IDs, tool name, bytes, execution status and duration, optional structured outcome. |
| `context.snapshot` | Request ID, estimator, capture stage, truncation, lineage and sequence, compaction generation, and ordered sized occurrences with optional tool result identities, text fingerprints, and call or skill IDs. |
| `skill.*`, `compaction.*` | Skill fingerprint, name and evidence, or compaction ID, trigger, result and optional usage. |
| `delegation.*`, `outcome.recorded` | Structured launcher evidence, or explicit outcome kind, status and counts. |

Event identities are permanent. A producer allocates increasing sequences, including for observations it drops. The reader ignores byte-identical repeats and excludes conflicting identities from aggregates. Independent implementations should use opaque IDs and the v1 health/capability fields to describe missing evidence.

The queue reserves capacity for lifecycle and finalized observations. It limits encoded queued records to 4 MiB, rejects records above 128 KiB, and rotates journals at 8 MiB. The producer reports dropped records when it can still write. A permanent write failure disables that producer and emits a generic diagnostic in Pi. The bounded shutdown wait gives pending writes a chance to finish. OS-buffered writes are the default. File sync is optional.

The reader accepts complete records, records safe error codes for invalid inputs, and leaves incomplete final records available for the next poll. SQLite stores the metadata projection and checkpoints in one transaction. Rebuild discards the projection and replays the journals. Copy the journal tree and key together when preserving existing path correlation, and use a separate location if the original is still receiving writes. Storage has no automatic expiry or task-level purge in this version. Moving a complete, stopped root to an archive preserves its independent replay history.

The observer uses a producer-side allowlist. Journals carry IDs, timestamps, status, numeric metadata, and bounded labels. Prompts, reasoning, raw tool arguments/results, source content, credentials, and local absolute paths stay outside the journal. Workspace and session file IDs are keyed fingerprints. Tool, model, skill and integration identifiers can still disclose local naming conventions. The reader performs a second projection and escapes text for the terminal and HTML.

## Compatibility and verification

The compatibility baseline is Pi 1.7.0. Pin that version when comparing measurements. The Git checkout contains separate package manifests. The top-level dstack package remains installable independently.

For a package and build check:

```sh
npm pack --dry-run ./pi-observe-extension
cargo fmt --check --manifest-path pi-observe-cli/Cargo.toml
cargo clippy --locked --manifest-path pi-observe-cli/Cargo.toml -- -D warnings
```

For an integration check, use a disposable Pi agent directory and workspace, an isolated journal root, and a deterministic provider. Exercise a successful and failing read, stop Pi, export HTML and JSON, and rebuild from the same journals. Check that task/run totals match across both exports and after replay. Add a native foreground and detached child with explicit observer loading to exercise the adapter. The same extension should load alongside dstack without configuring any dstack workflow.

The current implementation leaves exact transport-attempt accounting, provider-specific context reconstruction, detailed compaction lineage, historical retention and purge, and the reference-load performance benchmark for follow-up work.

See the [Pi extension API](https://docs.pi.dev/latest/extensions) and [pi-subagents](https://github.com/nicobailon/pi-subagents).
