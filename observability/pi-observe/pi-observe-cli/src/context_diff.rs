use crate::journal::Event;
use serde::Serialize;
use serde_json::Value;
use std::collections::BTreeMap;

#[derive(Serialize)]
pub struct Diff<'a> {
    status: &'static str,
    previous_request_id: Option<&'a str>,
    compactions_between: Option<u64>,
    retained_count: Option<usize>,
    estimated_tool_token_delta: Option<i64>,
    changes: Vec<Change<'a>>,
}

#[derive(Serialize)]
struct Change<'a> {
    tool_result_id: &'a str,
    tool: Option<&'a str>,
    tool_call_id: Option<&'a str>,
    origin_run_id: Option<&'a str>,
    kind: &'static str,
    evidence: &'static str,
    before_estimated_tokens: Option<u64>,
    after_estimated_tokens: Option<u64>,
    estimated_token_delta: i64,
}

#[derive(Serialize)]
pub struct Exposure<'a> {
    pub tool_result_id: &'a str,
    tool: Option<&'a str>,
    tool_call_id: Option<&'a str>,
    origin_run_id: Option<&'a str>,
    request_count: usize,
    estimated_exposure_tokens: u64,
    first_request_id: &'a str,
    last_request_id: &'a str,
    first_seen_at: &'a str,
    last_seen_at: &'a str,
}

#[derive(Clone, Copy)]
struct ToolResult<'a> {
    id: &'a str,
    tool: Option<&'a str>,
    call: Option<&'a str>,
    origin: Option<&'a str>,
    fingerprint: Option<&'a str>,
    tokens: u64,
}

struct Snapshot<'a> {
    event: &'a Event,
    request_id: &'a str,
    results: BTreeMap<&'a str, ToolResult<'a>>,
    missing_identity: bool,
}

impl<'a> Snapshot<'a> {
    fn new(event: &'a Event, request_id: &'a str) -> Self {
        let mut results = BTreeMap::new();
        let mut missing_identity = event
            .payload
            .get("unidentified_tool_results")
            .and_then(Value::as_u64)
            != Some(0);
        if let Some(occurrences) = event.payload.get("occurrences").and_then(Value::as_array) {
            for occurrence in occurrences {
                let Some(id) = occurrence["tool_result_id"].as_str() else {
                    if matches!(
                        occurrence["bucket"].as_str(),
                        Some("tool_results" | "delegation_results")
                    ) || occurrence["tool_call_id"].is_string()
                    {
                        missing_identity = true;
                    }
                    continue;
                };
                let Some(tokens) = occurrence["estimated_tokens"].as_u64() else {
                    missing_identity = true;
                    continue;
                };
                let result = ToolResult {
                    id,
                    tool: occurrence["tool_name"].as_str(),
                    call: occurrence["tool_call_id"].as_str(),
                    origin: occurrence["origin_run_id"].as_str(),
                    fingerprint: occurrence["text_fingerprint"].as_str(),
                    tokens,
                };
                missing_identity |= results.insert(id, result).is_some();
            }
        }
        Self {
            event,
            request_id,
            results,
            missing_identity,
        }
    }

    fn compaction_generation(&self) -> Option<u64> {
        self.field("compaction_generation").as_u64()
    }

    fn field(&self, field: &str) -> &Value {
        self.event.payload.get(field).unwrap_or(&Value::Null)
    }

    fn compare(&self, previous: Option<&Self>) -> Diff<'a> {
        let mut diff = Diff {
            status: "first_snapshot",
            previous_request_id: previous.map(|snapshot| snapshot.request_id),
            compactions_between: previous
                .and_then(Snapshot::compaction_generation)
                .zip(self.compaction_generation())
                .and_then(|(before, after)| after.checked_sub(before)),
            retained_count: None,
            estimated_tool_token_delta: None,
            changes: Vec::new(),
        };
        if !self.event.payload.contains_key("context_index") {
            diff.status = "legacy_snapshot";
            return diff;
        }
        let Some(previous) = previous else {
            return diff;
        };
        if self
            .field("context_index")
            .as_u64()
            .zip(previous.field("context_index").as_u64())
            .is_none_or(|(current, previous)| previous.checked_add(1) != Some(current))
        {
            diff.status = "intervening_snapshot_unavailable";
        } else if ["stage", "estimator", "provider", "model"]
            .into_iter()
            .any(|field| {
                !self.field(field).is_string() || self.field(field) != previous.field(field)
            })
        {
            diff.status = "different_capture_stage_or_model";
        } else if self.field("truncated") != false || previous.field("truncated") != false {
            diff.status = "truncated_snapshot";
        } else if self.missing_identity || previous.missing_identity {
            diff.status = "incomplete_tool_identity";
        } else {
            diff.status = "compared";
            let mut retained = 0;
            for (id, result) in &self.results {
                match previous.results.get(id) {
                    None => diff
                        .changes
                        .push(change(None, Some(result), "added", "presence")),
                    Some(before) => {
                        let changed_text = before
                            .fingerprint
                            .zip(result.fingerprint)
                            .is_some_and(|(before, after)| before != after);
                        if changed_text || before.tokens != result.tokens {
                            let evidence = if changed_text {
                                "text_fingerprint"
                            } else {
                                "estimated_size"
                            };
                            diff.changes.push(change(
                                Some(before),
                                Some(result),
                                "changed",
                                evidence,
                            ));
                        } else {
                            retained += 1;
                        }
                    }
                }
            }
            for (id, result) in &previous.results {
                if !self.results.contains_key(id) {
                    diff.changes
                        .push(change(Some(result), None, "removed", "presence"));
                }
            }
            diff.changes.sort_by(|a, b| {
                b.estimated_token_delta
                    .unsigned_abs()
                    .cmp(&a.estimated_token_delta.unsigned_abs())
                    .then_with(|| a.tool_result_id.cmp(b.tool_result_id))
            });
            diff.estimated_tool_token_delta =
                Some(diff.changes.iter().map(|r| r.estimated_token_delta).sum());
            diff.retained_count = Some(retained);
        }
        diff
    }
}

fn change<'a>(
    before: Option<&ToolResult<'a>>,
    after: Option<&ToolResult<'a>>,
    kind: &'static str,
    evidence: &'static str,
) -> Change<'a> {
    let result = after
        .or(before)
        .expect("a diff has at least one observation");
    Change {
        tool_result_id: result.id,
        tool: result.tool,
        tool_call_id: result.call,
        origin_run_id: result
            .origin
            .or_else(|| before.and_then(|item| item.origin)),
        kind,
        evidence,
        before_estimated_tokens: before.map(|item| item.tokens),
        after_estimated_tokens: after.map(|item| item.tokens),
        estimated_token_delta: after.map_or(0, |item| item.tokens as i64)
            - before.map_or(0, |item| item.tokens as i64),
    }
}

pub fn analyze<'a>(events: &[&'a Event]) -> (BTreeMap<&'a str, Diff<'a>>, Vec<Exposure<'a>>) {
    let mut snapshots: Vec<_> = events
        .iter()
        .copied()
        .filter(|event| event.kind == "context.snapshot")
        .collect();
    // Producer sequence remains monotonic when wall-clock time moves backwards.
    snapshots.sort_unstable_by_key(|event| (&event.producer_id, event.sequence));
    let mut previous = BTreeMap::new();
    let mut diffs = BTreeMap::new();
    let mut exposure = BTreeMap::new();
    for event in snapshots {
        let Some(request_id) = event.payload.get("request_id").and_then(Value::as_str) else {
            continue;
        };
        if diffs.contains_key(request_id) {
            continue;
        }
        let snapshot = Snapshot::new(event, request_id);
        let lineage = snapshot
            .event
            .payload
            .get("lineage_id")
            .and_then(Value::as_str);
        let key = lineage
            .zip(snapshot.event.session_id.as_deref())
            .map(|(lineage, session)| (snapshot.event.producer_id.as_str(), session, lineage));
        let prior = key.and_then(|key| previous.get(&key));
        diffs.insert(snapshot.request_id, snapshot.compare(prior));
        for result in snapshot.results.values() {
            let row = exposure.entry(result.id).or_insert(Exposure {
                tool_result_id: result.id,
                tool: result.tool,
                tool_call_id: result.call,
                origin_run_id: result.origin,
                request_count: 0,
                estimated_exposure_tokens: 0,
                first_request_id: snapshot.request_id,
                last_request_id: snapshot.request_id,
                first_seen_at: &event.occurred_at,
                last_seen_at: &event.occurred_at,
            });
            row.origin_run_id = row.origin_run_id.or(result.origin);
            let observed = (event.occurred_at.as_str(), snapshot.request_id);
            if observed < (row.first_seen_at, row.first_request_id) {
                (row.first_seen_at, row.first_request_id) = observed;
            }
            if observed > (row.last_seen_at, row.last_request_id) {
                (row.last_seen_at, row.last_request_id) = observed;
            }
            row.request_count += 1;
            row.estimated_exposure_tokens =
                row.estimated_exposure_tokens.saturating_add(result.tokens);
        }
        if let Some(key) = key {
            previous.insert(key, snapshot);
        }
    }
    let mut exposure: Vec<_> = exposure.into_values().collect();
    exposure.sort_unstable_by(|a, b| {
        b.estimated_exposure_tokens
            .cmp(&a.estimated_exposure_tokens)
            .then_with(|| a.tool_result_id.cmp(b.tool_result_id))
    });
    (diffs, exposure)
}
