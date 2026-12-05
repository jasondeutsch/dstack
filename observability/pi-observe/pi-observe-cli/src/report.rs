use crate::context_diff;
use crate::journal::{Event, Store};
use anyhow::Result;
use serde::Serialize;
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;
use std::time::{SystemTime, UNIX_EPOCH};

type Link<'a> = (Option<&'a str>, Option<&'a str>, Option<&'a str>);

const STALE_AFTER_MS: u64 = 20_000;

type Scope = (&'static str, String);

fn text<'a>(map: &'a Map<String, Value>, key: &str) -> Option<&'a str> {
    map.get(key).and_then(Value::as_str)
}

fn number(map: &Map<String, Value>, key: &str) -> Option<u64> {
    map.get(key).and_then(Value::as_u64)
}

#[derive(Default, Serialize)]
struct Totals {
    run_count: usize,
    finished_runs: usize,
    elapsed_wall_ms: Option<u64>,
    turn_count: usize,
    logical_request_count: usize,
    requests_with_usage: usize,
    unmatched_usage: usize,
    provider_boundary_count: usize,
    tool_call_count: usize,
    tool_errors: usize,
    tool_successes: usize,
    tool_not_executed: usize,
    tool_unknown: usize,
    tool_failure_rate: Option<f64>,
    compaction_count: usize,
    context_snapshot_count: usize,
    estimated_context_peak_tokens: Option<u64>,
    input_tokens: Option<u64>,
    output_tokens: Option<u64>,
    cache_read_tokens: Option<u64>,
    cache_read_ratio: Option<f64>,
    estimated_cost_usd_micros: Option<u64>,
    actual_billed_cost_usd_micros: Option<u64>,
}

#[derive(Default, Serialize)]
struct ToolStats {
    calls: usize,
    errors: usize,
    not_executed: usize,
    duration_samples: usize,
    p50_ms: Option<u64>,
    p95_ms: Option<u64>,
    max_ms: Option<u64>,
    observed_exposure_tokens: Option<u64>,
    #[serde(skip)]
    durations: Vec<u64>,
}

#[derive(Serialize)]
struct Run<'a> {
    id: &'a str,
    session_id: Option<&'a str>,
    workspace_id: Option<&'a str>,
    captured_task_id: Option<&'a str>,
    task_id: Option<&'a str>,
    parent_run_id: Option<&'a str>,
    parent_session_id: Option<&'a str>,
    delegation_id: Option<&'a str>,
    phase: Option<&'a str>,
    model: Option<&'a str>,
    attribution_source: Option<&'a str>,
    started_at: &'a str,
    finished_at: Option<&'a str>,
    duration_ms: Option<u64>,
    status: &'static str,
    #[serde(skip)]
    file_id: Option<&'a str>,
    #[serde(skip)]
    producer_id: &'a str,
}

fn add(total: &mut Option<u64>, value: Option<u64>) {
    if let Some(value) = value {
        *total = Some(total.unwrap_or(0).saturating_add(value));
    }
}

fn usage(totals: &mut Totals, value: &Value, cache_pair: &mut (u64, u64)) {
    let input = value["input_tokens"].as_u64();
    let read = value["cache_read_tokens"].as_u64();
    add(&mut totals.input_tokens, input);
    add(&mut totals.output_tokens, value["output_tokens"].as_u64());
    add(&mut totals.cache_read_tokens, read);
    if let (Some(input), Some(read)) = (input, read) {
        cache_pair.0 = cache_pair.0.saturating_add(input);
        cache_pair.1 = cache_pair.1.saturating_add(read);
    }
    match value["cost_kind"].as_str() {
        Some("estimated") => add(
            &mut totals.estimated_cost_usd_micros,
            value["cost_usd_micros"].as_u64(),
        ),
        Some("billed") => add(
            &mut totals.actual_billed_cost_usd_micros,
            value["cost_usd_micros"].as_u64(),
        ),
        _ => {}
    }
}

fn resolve_delegation<'a>(
    events: &'a [Event],
    runs: &mut BTreeMap<&'a str, Run<'a>>,
) -> (usize, usize) {
    let mut links: BTreeMap<&str, BTreeSet<Link<'_>>> = BTreeMap::new();
    for event in events.iter().filter(|e| e.kind == "delegation.link") {
        if let Some(file) = text(&event.payload, "child_session_file_id") {
            links.entry(file).or_default().insert((
                event.session_id.as_deref(),
                event.run_id.as_deref(),
                text(&event.payload, "delegation_id"),
            ));
        }
    }
    let mut by_file = BTreeMap::<_, Vec<_>>::new();
    for run in runs.values() {
        if let Some(file) = run.file_id {
            by_file.entry(file).or_default().push(run.id);
        }
    }
    let mut linked = 0;
    let mut unresolved = 0;
    for (file, candidates) in links {
        // A resumed session can represent several launches. Preserve the evidence
        // without assigning it to any particular run if the file alone is ambiguous.
        let Some([child_id]) = by_file.get(file).map(Vec::as_slice) else {
            unresolved += 1;
            continue;
        };
        if candidates.len() != 1 {
            unresolved += 1;
            continue;
        }
        let &(parent_session, parent_run, delegation) =
            candidates.first().expect("single candidate");
        if let Some(child) = runs
            .get_mut(child_id)
            .filter(|r| r.session_id != parent_session)
        {
            child.parent_run_id = child.parent_run_id.or(parent_run);
            child.parent_session_id = parent_session;
            child.delegation_id = child.delegation_id.or(delegation);
            linked += 1;
        } else {
            unresolved += 1;
        }
    }

    let inherited: Vec<_> = runs
        .values()
        .map(|run| {
            let mut cursor = run;
            let mut visited = BTreeSet::new();
            while cursor.attribution_source != Some("external_metadata")
                && visited.insert(cursor.id)
            {
                let Some(parent) = cursor.parent_run_id.and_then(|id| runs.get(id)) else {
                    break;
                };
                cursor = parent;
            }
            (
                run.id,
                if visited.contains(cursor.id)
                    && cursor.parent_run_id.and_then(|id| runs.get(id)).is_some()
                    && cursor.attribution_source != Some("external_metadata")
                {
                    run.task_id
                } else {
                    cursor.task_id
                },
            )
        })
        .collect();
    for (id, task) in inherited {
        let run = runs.get_mut(id).expect("run still exists");
        if run.task_id != task {
            run.task_id = task;
            run.attribution_source = Some("linked_parent");
        }
    }
    (linked, unresolved)
}

pub struct SessionSummary {
    pub id: String,
    pub status: &'static str,
    pub runs: usize,
    pub last_activity: String,
    pub model: Option<String>,
    pub workspace: Option<String>,
    pub git_ref: Option<String>,
    pub worktree: Option<String>,
    pub detached: bool,
}

#[derive(Default)]
struct ObservedSession<'a> {
    producers: BTreeMap<&'a str, (i64, bool)>,
    last_activity: &'a str,
    runs: usize,
    has_active_run: bool,
    model: Option<&'a str>,
    workspace: Option<&'a str>,
    git: Option<&'a Map<String, Value>>,
}

fn session_catalog(
    events: &[Event],
    runs: &BTreeMap<&str, Run<'_>>,
    last_activity_by_producer: &BTreeMap<&str, &str>,
    stopped: &BTreeSet<&str>,
    now: u64,
) -> Vec<SessionSummary> {
    let mut sessions = BTreeMap::<_, ObservedSession>::new();
    for event in events {
        let Some(id) = event.session_id.as_deref() else {
            continue;
        };
        let session = sessions.entry(id).or_default();
        let producer = session
            .producers
            .entry(event.producer_id.as_str())
            .or_insert((0, true));
        if event.sequence > producer.0 {
            match event.kind.as_str() {
                "session.started" => *producer = (event.sequence, true),
                "session.finished" => *producer = (event.sequence, false),
                _ => {}
            }
        }
        if event.kind != "producer.heartbeat" {
            session.last_activity = &event.occurred_at;
        }
        if event.kind == "session.started" {
            session.workspace = text(&event.payload, "workspace_name").or(session.workspace);
        }
        if event.kind == "session.workspace" {
            session.git = Some(&event.payload);
        }
        if matches!(
            event.kind.as_str(),
            "run.started" | "model.selected" | "model.request"
        ) {
            session.model = text(&event.payload, "model").or(session.model);
        }
    }
    for run in runs.values() {
        if let Some(session) = run.session_id.and_then(|id| sessions.get_mut(id)) {
            session.runs += 1;
            session.has_active_run |= run.status == "active"
                && session
                    .producers
                    .get(run.producer_id)
                    .is_some_and(|(_, open)| *open);
        }
    }
    let mut summaries: Vec<_> = sessions
        .into_iter()
        .map(|(id, session)| {
            let mut open = session
                .producers
                .iter()
                .filter(|(id, (_, open))| *open && !stopped.contains(*id))
                .peekable();
            let has_open_producer = open.peek().is_some();
            let recently_seen = open.any(|(id, _)| {
                last_activity_by_producer
                    .get(*id)
                    .and_then(|last| utc_ms(last))
                    .is_some_and(|last| now.saturating_sub(last) <= STALE_AFTER_MS)
            });
            let status = if session.has_active_run {
                "running"
            } else if recently_seen {
                "idle"
            } else if !has_open_producer {
                "closed"
            } else {
                "stale"
            };
            let repo = session.git.and_then(|git| text(git, "repo_name"));
            let subdir = session.git.and_then(|git| text(git, "workspace_relative"));
            let workspace = match (repo, subdir) {
                (Some(repo), Some(dir)) => Some(format!("{repo}/{dir}")),
                (Some(repo), None) => Some(repo.to_owned()),
                _ => session.workspace.map(str::to_owned),
            };
            SessionSummary {
                id: id.to_owned(),
                status,
                runs: session.runs,
                last_activity: session.last_activity.to_owned(),
                model: session.model.map(str::to_owned),
                workspace,
                git_ref: session
                    .git
                    .and_then(|git| text(git, "git_ref"))
                    .map(str::to_owned),
                worktree: session
                    .git
                    .filter(|git| {
                        git.get("git_linked_worktree").and_then(Value::as_bool) == Some(true)
                    })
                    .and_then(|git| text(git, "worktree_name"))
                    .map(str::to_owned),
                detached: session
                    .git
                    .and_then(|git| git.get("git_detached"))
                    .and_then(Value::as_bool)
                    .unwrap_or(false),
            }
        })
        .collect();
    summaries.sort_unstable_by(|a, b| {
        b.last_activity
            .cmp(&a.last_activity)
            .then_with(|| a.id.cmp(&b.id))
    });
    summaries
}

pub fn snapshot(store: &mut Store, scope: Option<&Scope>) -> Result<Value> {
    snapshot_data(store, scope, false).map(|(data, _)| data)
}

pub fn live_snapshot(
    store: &mut Store,
    scope: Option<&Scope>,
) -> Result<(Value, Vec<SessionSummary>)> {
    snapshot_data(store, scope, true)
}

fn snapshot_data(
    store: &mut Store,
    scope: Option<&Scope>,
    include_sessions: bool,
) -> Result<(Value, Vec<SessionSummary>)> {
    let tx = store.0.transaction()?;
    let events: Vec<Event> = {
        let mut query = tx.prepare("SELECT body FROM events ORDER BY time, producer, seq")?;
        let bodies = query.query_map([], |r| r.get::<_, String>(0))?;
        bodies
            .map(|body| Ok(serde_json::from_str(&body?)?))
            .collect::<Result<_>>()?
    };
    let diagnostics = {
        let mut query = tx.prepare("SELECT producer, segment, offset, code FROM diagnostics ORDER BY producer, segment, offset, code")?;
        let rows = query.query_map([], |r| {
            Ok(json!({
                "producer_id": r.get::<_, String>(0)?, "segment": r.get::<_, String>(1)?,
                "offset": r.get::<_, u64>(2)?, "code": r.get::<_, String>(3)?,
            }))
        })?;
        rows.collect::<rusqlite::Result<Vec<_>>>()?
    };
    let producers = {
        let mut query = tx.prepare("SELECT id, created_at, pi_version, producer_version, capabilities FROM producers ORDER BY id")?;
        let rows = query.query_map([], |r| Ok(json!({
            "producer_id": r.get::<_, String>(0)?, "created_at": r.get::<_, String>(1)?,
            "pi_version": r.get::<_, Option<String>>(2)?, "producer_version": r.get::<_, Option<String>>(3)?,
            "capabilities": serde_json::from_str::<Value>(&r.get::<_, String>(4)?).unwrap_or(Value::Null),
        })))?;
        rows.collect::<rusqlite::Result<Vec<_>>>()?
    };
    tx.commit()?;

    let mut runs = BTreeMap::new();
    let mut last = BTreeMap::new();
    let mut stopped = BTreeSet::new();
    let mut sequences = BTreeMap::<&str, BTreeSet<i64>>::new();
    let mut finishes = BTreeMap::new();
    let mut workspaces = BTreeMap::new();
    let mut loss = 0_u64;
    for event in &events {
        let producer = event.producer_id.as_str();
        sequences
            .entry(producer)
            .or_default()
            .insert(event.sequence);
        last.insert(producer, event.occurred_at.as_str());
        let p = &event.payload;
        if let (Some(session), Some(workspace)) =
            (event.session_id.as_deref(), text(p, "workspace_id"))
        {
            workspaces.insert(session, workspace);
        }
        match event.kind.as_str() {
            "run.started" => {
                let Some(id) = event.run_id.as_deref() else {
                    continue;
                };
                runs.entry(id).or_insert(Run {
                    id,
                    session_id: event.session_id.as_deref(),
                    workspace_id: text(p, "workspace_id"),
                    captured_task_id: event.task_id.as_deref(),
                    task_id: event.task_id.as_deref(),
                    phase: event.phase.as_deref(),
                    parent_run_id: text(p, "parent_run_id"),
                    parent_session_id: None,
                    delegation_id: text(p, "delegation_id"),
                    model: text(p, "model"),
                    attribution_source: text(p, "attribution_source"),
                    started_at: &event.occurred_at,
                    finished_at: None,
                    duration_ms: None,
                    status: "active",
                    file_id: text(p, "session_file_id"),
                    producer_id: producer,
                });
            }
            "run.finished" => {
                if let Some(id) = event.run_id.as_deref() {
                    finishes.insert(id, event);
                }
            }
            "producer.stopped" => {
                stopped.insert(producer);
            }
            "producer.loss" => loss = loss.saturating_add(number(p, "count").unwrap_or(0)),
            _ => {}
        }
    }
    let now = SystemTime::now().duration_since(UNIX_EPOCH)?.as_millis() as u64;
    for run in runs.values_mut() {
        if let Some(event) = finishes.get(run.id) {
            run.finished_at = Some(&event.occurred_at);
            run.duration_ms = number(&event.payload, "duration_ms");
            run.status = "ended";
        } else if stopped.contains(run.producer_id) {
            run.status = "incomplete";
        } else if last
            .get(run.producer_id)
            .and_then(|s| utc_ms(s))
            .is_some_and(|time| now.saturating_sub(time) > STALE_AFTER_MS)
        {
            run.status = "stale";
        }
    }
    let sessions = if include_sessions {
        session_catalog(&events, &runs, &last, &stopped, now)
    } else {
        Vec::new()
    };
    let (linked_delegations, unresolved_delegations) = resolve_delegation(&events, &mut runs);
    let mut async_links = BTreeMap::new();
    for e in &events {
        if matches!(e.kind.as_str(), "delegation.observed" | "delegation.link") {
            if let Some(id) = text(&e.payload, "delegation_id") {
                let entry = async_links.entry(id).or_insert((false, false));
                if e.kind == "delegation.observed" {
                    entry.0 = true;
                } else {
                    entry.1 = true;
                }
            }
        }
    }
    let unlinked_launches = async_links
        .values()
        .filter(|(observed, linked)| *observed && !*linked)
        .count();
    let matches = |event: &Event| {
        let run = event.run_id.as_deref().and_then(|id| runs.get(id));
        let Some((kind, value)) = scope else {
            return true;
        };
        let actual = match *kind {
            "task" => run.and_then(|r| r.task_id).or(event.task_id.as_deref()),
            "run" => event.run_id.as_deref(),
            "session" => event.session_id.as_deref(),
            "workspace" => run.and_then(|r| r.workspace_id).or_else(|| {
                event
                    .session_id
                    .as_deref()
                    .and_then(|session| workspaces.get(session).copied())
            }),
            _ => None,
        };
        actual == Some(value.as_str())
    };
    let selected: Vec<_> = events.iter().filter(|event| matches(event)).collect();
    let included: BTreeSet<_> = selected
        .iter()
        .filter_map(|event| event.run_id.as_deref())
        .collect();
    let visible_runs: Vec<_> = runs
        .values()
        .filter(|run| included.contains(run.id))
        .collect();
    let mut tasks: BTreeMap<&str, (usize, usize, usize)> = BTreeMap::new();
    for run in &visible_runs {
        if let Some(task) = run.task_id {
            let totals = tasks.entry(task).or_default();
            totals.0 += 1;
            totals.1 += usize::from(run.status == "active");
            totals.2 += usize::from(matches!(run.status, "stale" | "incomplete"));
        }
    }
    let tasks: Vec<_> = tasks.into_iter().map(|(id, (runs, active, incomplete))|
        json!({ "task_id": id, "runs": runs, "active_runs": active, "incomplete_runs": incomplete })).collect();
    let (totals, tools, requests, mut contexts, skills, calls, compactions) =
        aggregate(&selected, &visible_runs, now);
    let (diffs, tool_result_exposure) = context_diff::analyze(&selected);
    for context in &mut contexts {
        let diff = context["snapshot"]["request_id"]
            .as_str()
            .and_then(|id| diffs.get(id));
        context["tool_result_diff"] = json!(diff);
    }
    let outcomes: Vec<_> = selected
        .iter()
        .filter(|event| event.kind == "outcome.recorded")
        .map(|event| detail(event))
        .collect();
    let delegation: Vec<_> = selected
        .iter()
        .filter(|event| event.kind.starts_with("delegation."))
        .map(|event| detail(event))
        .collect();
    let model_changes: Vec<_> = selected
        .iter()
        .filter(|event| event.kind == "model.selected")
        .map(|event| detail(event))
        .collect();
    let watermark: BTreeMap<_, _> = sequences
        .iter()
        .filter_map(|(name, seq)| seq.last().copied().map(|last| (*name, last)))
        .collect();
    let gaps = sequences
        .values()
        .map(|seq| {
            seq.last()
                .copied()
                .unwrap_or_default()
                .saturating_sub(seq.len() as i64)
        })
        .sum::<i64>();
    let recent: Vec<_> = selected
        .iter()
        .rev()
        .filter(|e| !e.kind.starts_with("producer."))
        .take(40)
        .map(|event| {
            json!({
                "occurred_at": event.occurred_at, "type": event.kind, "run_id": event.run_id,
                "tool": text(&event.payload, "tool"), "status": text(&event.payload, "status"),
            })
        })
        .collect();
    Ok((
        json!({
            "schema_version": 1, "metric_definition_version": "0.2",
            "scope": scope.map(|(kind, id)| json!({ "kind": kind, "id": id })),
            "as_of_unix_ms": now, "cutoff_at": events.last().map(|e| &e.occurred_at), "watermark": watermark,
            "partial": visible_runs.iter().any(|run| run.status != "ended") || gaps > 0 ||
                totals.requests_with_usage < totals.logical_request_count || totals.tool_unknown > 0 ||
                loss > 0 || !diagnostics.is_empty() || unresolved_delegations > 0 || unlinked_launches > 0,
            "summary": totals, "tasks": tasks, "runs": visible_runs, "tools": tools, "tool_calls": calls,
            "requests": requests, "context_snapshots": contexts, "tool_result_exposure": tool_result_exposure, "skill_evidence": skills, "compactions": compactions,
            "recent_events": recent, "outcomes": outcomes, "delegations": delegation, "model_changes": model_changes,
            "diagnostics": {
                "producer_count": producers.len(), "producers": producers, "last_event_at": last,
                "records": diagnostics, "sequence_gaps": gaps, "producer_reported_loss": loss,
                "linked_child_sessions": linked_delegations, "unresolved_child_sessions": unresolved_delegations,
                "async_launches_without_session_link": unlinked_launches,
            }
        }),
        sessions,
    ))
}

#[allow(clippy::type_complexity)]
fn aggregate(
    events: &[&Event],
    runs: &[&Run],
    now: u64,
) -> (
    Totals,
    BTreeMap<String, ToolStats>,
    Vec<Value>,
    Vec<Value>,
    Vec<Value>,
    Vec<Value>,
    Vec<Value>,
) {
    let mut totals = Totals {
        run_count: runs.len(),
        finished_runs: runs.iter().filter(|run| run.status == "ended").count(),
        ..Totals::default()
    };
    if let Some(start) = runs.iter().filter_map(|run| utc_ms(run.started_at)).min() {
        let end = runs
            .iter()
            .filter_map(|run| match run.status {
                "active" => Some(now),
                _ => run.finished_at.and_then(utc_ms),
            })
            .max();
        if runs
            .iter()
            .all(|run| matches!(run.status, "active" | "ended"))
        {
            totals.elapsed_wall_ms = end.and_then(|end| end.checked_sub(start));
        }
    }
    let mut turns = BTreeSet::new();
    let mut requests: BTreeMap<&str, (&Event, Option<&Event>, bool)> = BTreeMap::new();
    let mut pending_usage: BTreeMap<&str, &Event> = BTreeMap::new();
    let mut boundaries = BTreeSet::new();
    let mut calls = BTreeMap::new();
    let mut tool_transcript = BTreeMap::new();
    let mut model_transcript = BTreeMap::new();
    let mut contexts = Vec::new();
    let mut skills = Vec::new();
    let mut compactions = Vec::new();
    let mut exposure = BTreeMap::<(_, _), u64>::new();
    let mut cache = (0, 0);
    for event in events {
        let p = &event.payload;
        match event.kind.as_str() {
            "turn.started" => {
                if let Some(turn) = &event.turn_id {
                    turns.insert(turn);
                }
            }
            "model.request" => {
                if let Some(id) = text(p, "request_id") {
                    requests.entry(id).or_insert((*event, None, false));
                }
            }
            "model.usage" => {
                if let Some(id) = text(p, "request_id") {
                    pending_usage.entry(id).or_insert(event);
                } else {
                    totals.unmatched_usage += 1;
                }
            }
            "model.provider_boundary" => {
                if let Some(id) = text(p, "request_id") {
                    boundaries.insert(id);
                }
            }
            "model.transcript" => {
                if let (Some(run), Some(request), Some(entry)) = (
                    event.run_id.as_deref(),
                    text(p, "request_id"),
                    text(p, "native_entry_id"),
                ) {
                    model_transcript.insert((run, request), entry);
                }
            }
            "tool.requested" | "tool.finished" => {
                if let (Some(run), Some(call)) = (event.run_id.as_deref(), text(p, "call_id")) {
                    let pair = calls.entry((run, call)).or_insert((None, None));
                    if event.kind == "tool.requested" {
                        pair.0 = Some(*event);
                    } else {
                        pair.1 = Some(*event);
                    }
                }
            }
            "tool.transcript" => {
                if let (Some(run), Some(call), Some(timestamp)) = (
                    event.run_id.as_deref(),
                    text(p, "call_id"),
                    number(p, "native_message_timestamp_ms"),
                ) {
                    tool_transcript.insert((run, call), timestamp);
                }
            }
            "context.snapshot" => {
                let mut buckets: BTreeMap<&str, u64> = BTreeMap::new();
                let mut opaque_blocks = 0_u64;
                if let Some(occurrences) = p.get("occurrences").and_then(Value::as_array) {
                    for occurrence in occurrences {
                        let size = occurrence["estimated_tokens"].as_u64().unwrap_or(0);
                        let bucket = occurrence["bucket"].as_str().unwrap_or("other");
                        let total = buckets.entry(bucket).or_default();
                        *total = total.saturating_add(size);
                        opaque_blocks = opaque_blocks
                            .saturating_add(occurrence["opaque_blocks"].as_u64().unwrap_or(0));
                        let origin = if occurrence["tool_result_id"].is_string() {
                            occurrence["origin_run_id"].as_str()
                        } else if !p.contains_key("context_index") {
                            event.run_id.as_deref()
                        } else {
                            None
                        };
                        if let (Some(run), Some(call)) =
                            (origin, occurrence["tool_call_id"].as_str())
                        {
                            let count = exposure.entry((run, call)).or_default();
                            *count = count.saturating_add(size);
                        }
                    }
                }
                let estimate = buckets
                    .values()
                    .fold(0_u64, |sum, amount| sum.saturating_add(*amount));
                if p.get("truncated").and_then(Value::as_bool) != Some(true) && opaque_blocks == 0 {
                    totals.estimated_context_peak_tokens = Some(
                        totals
                            .estimated_context_peak_tokens
                            .unwrap_or(0)
                            .max(estimate),
                    );
                }
                contexts.push(json!({
                    "occurred_at": event.occurred_at, "run_id": event.run_id, "snapshot": p,
                    "estimated_text_tokens": estimate, "opaque_blocks": opaque_blocks, "buckets": buckets,
                }));
            }
            "compaction.finished" => {
                if text(p, "status") == Some("success") {
                    totals.compaction_count += 1;
                }
                if let Some(value) = p.get("usage") {
                    usage(&mut totals, value, &mut cache);
                }
                compactions.push(detail(event));
            }
            "compaction.started" => compactions.push(detail(event)),
            "skill.advertised" | "skill.selected" | "skill.loaded" => skills.push(detail(event)),
            _ => {}
        }
    }
    for (key, event) in pending_usage {
        if let Some(row) = requests.get_mut(key) {
            if row.0.run_id == event.run_id {
                row.1 = Some(event);
                if let Some(value) = event.payload.get("usage").filter(|v| v.is_object()) {
                    totals.requests_with_usage += 1;
                    usage(&mut totals, value, &mut cache);
                }
                continue;
            }
        }
        totals.unmatched_usage += 1;
    }
    for key in boundaries {
        if let Some(row) = requests.get_mut(key) {
            row.2 = true;
            totals.provider_boundary_count += 1;
        }
    }
    totals.turn_count = turns.len();
    totals.logical_request_count = requests.len();
    totals.context_snapshot_count = contexts.len();
    if cache.0 != 0 {
        totals.cache_read_ratio = Some(cache.1 as f64 / cache.0 as f64);
    }

    let mut tool_stats: BTreeMap<String, ToolStats> = BTreeMap::new();
    let mut tool_calls = Vec::new();
    for ((run, call), (start, finish)) in calls {
        let name = finish
            .or(start)
            .and_then(|e| text(&e.payload, "tool"))
            .unwrap_or("unknown");
        let stats = tool_stats.entry(name.to_owned()).or_default();
        stats.calls += 1;
        totals.tool_call_count += 1;
        let status = finish.and_then(|e| text(&e.payload, "status"));
        match status {
            Some("success") => totals.tool_successes += 1,
            Some("error") => {
                totals.tool_errors += 1;
                stats.errors += 1;
            }
            Some("not_executed") => {
                totals.tool_not_executed += 1;
                stats.not_executed += 1;
            }
            _ => totals.tool_unknown += 1,
        }
        if let Some(duration) = finish.and_then(|e| number(&e.payload, "duration_ms")) {
            stats.durations.push(duration);
        }
        let observed = exposure.get(&(run, call)).copied();
        add(&mut stats.observed_exposure_tokens, observed);
        tool_calls.push(json!({
            "run_id": run, "call_id": call, "tool": name, "status": status,
            "session_id": finish.or(start).and_then(|event| event.session_id.as_deref()),
            "native_message_timestamp_ms": tool_transcript.get(&(run, call)),
            "requested_at": start.map(|e| &e.occurred_at), "finished_at": finish.map(|e| &e.occurred_at),
            "requested": start.map(|e| &e.payload), "finished": finish.map(|e| &e.payload),
            "observed_exposure_tokens": observed,
        }));
    }
    tool_calls.sort_by(|a, b| {
        tool_call_time(a)
            .cmp(tool_call_time(b))
            .then_with(|| a["call_id"].as_str().cmp(&b["call_id"].as_str()))
    });
    let executions = totals.tool_errors + totals.tool_successes;
    if executions != 0 {
        totals.tool_failure_rate = Some(totals.tool_errors as f64 / executions as f64);
    }
    for stats in tool_stats.values_mut() {
        stats.durations.sort_unstable();
        let count = stats.durations.len();
        stats.duration_samples = count;
        if count > 0 {
            stats.p50_ms = Some(stats.durations[(count * 50).div_ceil(100) - 1]);
            stats.p95_ms = Some(stats.durations[(count * 95).div_ceil(100) - 1]);
            stats.max_ms = stats.durations.last().copied();
        }
    }
    let request_limits: BTreeMap<_, _> = requests
        .iter()
        .filter_map(|(id, (event, _, _))| {
            number(&event.payload, "context_limit_tokens")
                .filter(|capacity| *capacity != 0)
                .map(|capacity| (id.to_string(), capacity))
        })
        .collect();
    for context in &mut contexts {
        let request = context["snapshot"]["request_id"].as_str();
        let capacity = request.and_then(|id| request_limits.get(id).copied());
        let complete = context["snapshot"]["truncated"] == false && context["opaque_blocks"] == 0;
        let input = context["estimated_text_tokens"].as_u64();
        context["context_limit_tokens"] = json!(capacity);
        context["estimated_input_only_utilization"] = json!(if complete {
            input
                .zip(capacity)
                .map(|(input, capacity)| input as f64 / capacity as f64)
        } else {
            None
        });
    }
    let mut requests: Vec<_> = requests.into_values().collect();
    requests.sort_by_key(|(request, _, _)| {
        (&request.occurred_at, &request.producer_id, request.sequence)
    });
    let requests = requests.into_iter().map(|(request, usage, seen)| {
        let native_entry = request.run_id.as_deref().zip(text(&request.payload, "request_id"))
            .and_then(|key| model_transcript.get(&key));
        json!({
        "occurred_at": request.occurred_at, "request": request.payload, "run_id": request.run_id,
        "session_id": request.session_id,
        "native_entry_id": native_entry,
        "provider_boundary_seen": seen, "result": usage.map(|e| &e.payload),
    })}).collect();
    (
        totals,
        tool_stats,
        requests,
        contexts,
        skills,
        tool_calls,
        compactions,
    )
}

fn tool_call_time(call: &Value) -> &str {
    call["finished_at"]
        .as_str()
        .or_else(|| call["requested_at"].as_str())
        .unwrap_or("")
}

fn detail(event: &Event) -> Value {
    json!({ "type": event.kind, "run_id": event.run_id, "session_id": event.session_id,
        "occurred_at": event.occurred_at, "payload": event.payload })
}

pub(crate) fn utc_ms(value: &str) -> Option<u64> {
    let part = |start, end| value.get(start..end)?.parse::<u64>().ok();
    let year = part(0, 4)?;
    let month = part(5, 7)?;
    let day = part(8, 10)?;
    let hour = part(11, 13)?;
    let minute = part(14, 16)?;
    let second = part(17, 19)?;
    let ms = part(20, 23).unwrap_or(0);
    if year < 1970 || !(1..=12).contains(&month) || hour > 23 || minute > 59 || second > 60 {
        return None;
    }
    let february = if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) {
        29
    } else {
        28
    };
    let months = [31, february, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    if day == 0 || day > months[month as usize - 1] {
        return None;
    }
    let leap_years = |year: u64| year / 4 - year / 100 + year / 400;
    let days = (year - 1970) * 365 + leap_years(year - 1) - leap_years(1969)
        + months[..month as usize - 1].iter().sum::<u64>()
        + day
        - 1;
    Some(((days * 24 + hour) * 3600 + minute * 60 + second) * 1000 + ms)
}

fn escape(value: &str) -> String {
    value
        .chars()
        .filter(|c| !c.is_control())
        .map(|c| match c {
            '&' => "&amp;".to_owned(),
            '<' => "&lt;".to_owned(),
            '>' => "&gt;".to_owned(),
            '"' => "&quot;".to_owned(),
            '\'' => "&#39;".to_owned(),
            _ => c.to_string(),
        })
        .collect()
}

pub fn display(value: &Value) -> String {
    match value {
        Value::String(text) => text.chars().filter(|c| !c.is_control()).collect(),
        Value::Null => "unknown".to_owned(),
        other => other.to_string(),
    }
}

fn row(html: &mut String, values: &[&Value]) {
    html.push_str("<tr>");
    cells(html, values);
    html.push_str("</tr>");
}

fn cells(html: &mut String, values: &[&Value]) {
    for value in values {
        let _ = write!(html, "<td>{}</td>", escape(&display(value)));
    }
}

pub fn context_diff_status(diff: &Value) -> &'static str {
    match diff["status"].as_str() {
        Some("compared") => "Compared",
        Some("first_snapshot") => "Baseline",
        Some("legacy_snapshot") => "Older journal",
        Some("intervening_snapshot_unavailable") => "Missing intervening snapshot",
        Some("different_capture_stage_or_model") => "Capture stage or model changed",
        Some("truncated_snapshot") => "Truncated snapshot",
        Some("incomplete_tool_identity") => "Incomplete tool identity",
        _ => "Unavailable",
    }
}

fn table(html: &mut String, title: &str, headers: &[&str]) {
    let _ = write!(
        html,
        "<section><h2>{title}</h2><div class=scroll><table><thead><tr>"
    );
    for header in headers {
        let _ = write!(html, "<th scope=col>{header}</th>");
    }
    html.push_str("</tr></thead><tbody>");
}

const END_TABLE: &str = "</tbody></table></div></section>";

pub fn html(data: &Value) -> String {
    let mut html = String::from(
        r#"<!doctype html><html lang="en"><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; style-src 'unsafe-inline'">
<title>Pi Observe report</title><style>
body{margin:2rem auto;padding:0 1rem;max-width:75rem;font:1rem/1.5 system-ui;color:#172a32;background:#f5f8f9}
h1{margin-bottom:.2em} section{margin:1.2rem 0;padding:1rem;background:white;border:1px solid #cad9dd;border-radius:.5rem}
h2{margin-top:0}.scroll{overflow:auto}table{width:100%;border-collapse:collapse}th,td{padding:.45rem .6rem;text-align:left;border-bottom:1px solid #dce5e8;overflow-wrap:anywhere}th{background:#e8f2f2}
svg{width:100%;height:100px;border-bottom:1px solid #cad9dd}small{color:#405963}@media print{body,section{background:white}section{break-inside:auto}}
</style><main><h1>Pi Observe</h1>"#,
    );
    let _ = write!(html, "<p>Snapshot through {} · {}</p><p><small>Context estimates cover visible transcript text. Usage coverage and capture gaps appear below.</small></p>",
        escape(&display(&data["cutoff_at"])), if data["partial"] == true { "Partial telemetry" } else { "Snapshot" });
    table(&mut html, "Summary", &["Metric", "Value"]);
    if let Some(summary) = data["summary"].as_object() {
        for (name, value) in summary {
            row(&mut html, &[&json!(name.replace('_', " ")), value]);
        }
    }
    html.push_str(END_TABLE);
    table(
        &mut html,
        "Runs",
        &[
            "Run",
            "Task / group",
            "Parent run",
            "Session",
            "Stage",
            "Model",
            "Status",
            "Duration (ms)",
        ],
    );
    for run in array(data, "runs") {
        row(
            &mut html,
            &[
                &run["id"],
                &run["task_id"],
                &run["parent_run_id"],
                &run["session_id"],
                &run["phase"],
                &run["model"],
                &run["status"],
                &run["duration_ms"],
            ],
        );
    }
    html.push_str(END_TABLE);
    table(
        &mut html,
        "Tools",
        &[
            "Tool",
            "Calls",
            "Errors",
            "Unexecuted",
            "Samples",
            "p95 (ms)",
            "Observed exposure (estimated tokens)",
        ],
    );
    if let Some(tools) = data["tools"].as_object() {
        for (name, tool) in tools {
            row(
                &mut html,
                &[
                    &json!(name),
                    &tool["calls"],
                    &tool["errors"],
                    &tool["not_executed"],
                    &tool["duration_samples"],
                    &tool["p95_ms"],
                    &tool["observed_exposure_tokens"],
                ],
            );
        }
    }
    html.push_str(END_TABLE);
    let contexts = array(data, "context_snapshots");
    let chart: Vec<_> = contexts
        .iter()
        .rev()
        .take(120)
        .rev()
        .filter_map(|v| v["estimated_text_tokens"].as_u64())
        .collect();
    if let Some(peak) = chart.iter().max().filter(|n| **n > 0) {
        html.push_str("<section><h2>Recent context estimates</h2><p>Up to 120 request snapshots in event order. Estimated text tokens. See the numeric breakdown below.</p><svg role=img aria-label='Recent estimated text tokens' viewBox='0 0 480 100' preserveAspectRatio='none'>");
        for (index, tokens) in chart.iter().enumerate() {
            let width = 480.0 / chart.len() as f64;
            let height = *tokens as f64 / *peak as f64 * 95.0;
            let _ = write!(
                html,
                "<rect x='{:.2}' y='{:.2}' width='{:.2}' height='{:.2}' fill='#23727a'/>",
                index as f64 * width,
                100.0 - height,
                width * 0.82,
                height
            );
        }
        html.push_str("</svg></section>");
    }
    table(
        &mut html,
        "Context and usage",
        &[
            "Request",
            "Run",
            "Model",
            "Input tokens",
            "Output tokens",
            "Provider boundary",
        ],
    );
    for request in array(data, "requests") {
        row(
            &mut html,
            &[
                &request["request"]["request_id"],
                &request["run_id"],
                &request["request"]["model"],
                &request["result"]["usage"]["input_tokens"],
                &request["result"]["usage"]["output_tokens"],
                &request["provider_boundary_seen"],
            ],
        );
    }
    html.push_str(END_TABLE);
    table(
        &mut html,
        "Context breakdown",
        &[
            "Request",
            "Estimated text tokens",
            "Opaque blocks",
            "Truncated",
            "Estimated buckets",
            "Tool comparison",
            "Retained results",
            "Tool token change",
            "Compactions since prior",
        ],
    );
    for context in contexts {
        let diff = &context["tool_result_diff"];
        row(
            &mut html,
            &[
                &context["snapshot"]["request_id"],
                &context["estimated_text_tokens"],
                &context["opaque_blocks"],
                &context["snapshot"]["truncated"],
                &context["buckets"],
                &json!(context_diff_status(diff)),
                &diff["retained_count"],
                &diff["estimated_tool_token_delta"],
                &diff["compactions_between"],
            ],
        );
    }
    html.push_str(END_TABLE);
    tool_result_sections(&mut html, data, contexts);
    table(
        &mut html,
        "Skill evidence",
        &["Event", "Skill", "Run", "Evidence"],
    );
    for skill in array(data, "skill_evidence") {
        row(
            &mut html,
            &[
                &skill["type"],
                &skill["payload"]["name"],
                &skill["run_id"],
                &skill["payload"]["evidence"],
            ],
        );
    }
    html.push_str(END_TABLE);
    table(
        &mut html,
        "Compaction",
        &["Event", "Session", "Reason", "Status", "Duration (ms)"],
    );
    for entry in array(data, "compactions") {
        row(
            &mut html,
            &[
                &entry["type"],
                &entry["session_id"],
                &entry["payload"]["reason"],
                &entry["payload"]["status"],
                &entry["payload"]["duration_ms"],
            ],
        );
    }
    html.push_str(END_TABLE);
    table(
        &mut html,
        "Explicit outcomes",
        &["Kind", "Status", "Passed", "Failed", "Run"],
    );
    for entry in array(data, "outcomes") {
        row(
            &mut html,
            &[
                &entry["payload"]["kind"],
                &entry["payload"]["status"],
                &entry["payload"]["passed"],
                &entry["payload"]["failed"],
                &entry["run_id"],
            ],
        );
    }
    html.push_str(END_TABLE);
    table(&mut html, "Diagnostics", &["Metric", "Value"]);
    for key in [
        "producer_count",
        "sequence_gaps",
        "producer_reported_loss",
        "linked_child_sessions",
        "unresolved_child_sessions",
        "async_launches_without_session_link",
    ] {
        row(
            &mut html,
            &[&json!(key.replace('_', " ")), &data["diagnostics"][key]],
        );
    }
    for record in array(&data["diagnostics"], "records") {
        row(&mut html, &[&record["code"], &record["producer_id"]]);
    }
    html.push_str(END_TABLE);
    html.push_str("</main></html>\n");
    html
}

fn tool_result_sections(html: &mut String, data: &Value, contexts: &[Value]) {
    table(
        html,
        "Tool result changes",
        &[
            "Request",
            "Previous request",
            "Change",
            "Tool result",
            "Estimated tokens before",
            "Estimated tokens after",
            "Evidence",
        ],
    );
    let mut shown = false;
    for context in contexts {
        let diff = &context["tool_result_diff"];
        for change in array(diff, "changes") {
            shown = true;
            html.push_str("<tr>");
            cells(
                html,
                &[
                    &context["snapshot"]["request_id"],
                    &diff["previous_request_id"],
                    &change["kind"],
                ],
            );
            let _ = write!(
                html,
                "<td><a href=\"#result-{}\">{} {}</a></td>",
                escape(&display(&change["tool_result_id"])),
                escape(&display(&change["tool"])),
                escape(&display(&change["tool_call_id"]))
            );
            cells(
                html,
                &[
                    &change["before_estimated_tokens"],
                    &change["after_estimated_tokens"],
                    &change["evidence"],
                ],
            );
            html.push_str("</tr>");
        }
    }
    if !shown {
        html.push_str(
            "<tr><td colspan=7>No comparable tool result changes in this scope.</td></tr>",
        );
    }
    html.push_str(END_TABLE);
    table(
        html,
        "Tool result exposure",
        &[
            "Tool",
            "Origin run",
            "Call",
            "Observed requests",
            "Estimated exposure tokens",
            "First request",
            "Last request",
        ],
    );
    let calls: BTreeSet<_> = array(data, "tool_calls")
        .iter()
        .filter_map(|call| Some((call["run_id"].as_str()?, call["call_id"].as_str()?)))
        .collect();
    for result in array(data, "tool_result_exposure") {
        let _ = write!(
            html,
            "<tr id=\"result-{}\">",
            escape(&display(&result["tool_result_id"]))
        );
        cells(html, &[&result["tool"], &result["origin_run_id"]]);
        let origin = result["origin_run_id"]
            .as_str()
            .zip(result["tool_call_id"].as_str());
        if let Some((run, call)) = origin.filter(|key| calls.contains(key)) {
            let _ = write!(
                html,
                "<td><a href=\"#call-{}-{}\">{}</a></td>",
                escape(run),
                escape(call),
                escape(call)
            );
        } else {
            cells(html, &[&result["tool_call_id"]]);
        }
        cells(
            html,
            &[
                &result["request_count"],
                &result["estimated_exposure_tokens"],
                &result["first_request_id"],
                &result["last_request_id"],
            ],
        );
        html.push_str("</tr>");
    }
    html.push_str(END_TABLE);
    table(
        html,
        "Tool calls",
        &[
            "Tool",
            "Run",
            "Call",
            "Status",
            "Duration (ms)",
            "Result bytes",
        ],
    );
    for call in array(data, "tool_calls") {
        let _ = write!(
            html,
            "<tr id=\"call-{}-{}\">",
            escape(&display(&call["run_id"])),
            escape(&display(&call["call_id"]))
        );
        cells(
            html,
            &[
                &call["tool"],
                &call["run_id"],
                &call["call_id"],
                &call["status"],
                &call["finished"]["duration_ms"],
                &call["finished"]["result_bytes"],
            ],
        );
        html.push_str("</tr>");
    }
    html.push_str(END_TABLE);
}

pub fn array<'a>(data: &'a Value, key: &str) -> &'a [Value] {
    data[key].as_array().map_or(&[], Vec::as_slice)
}
