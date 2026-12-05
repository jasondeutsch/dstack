use anyhow::{bail, Context, Result};
use rusqlite::{params, Connection, OptionalExtension, Transaction, TransactionBehavior};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use sha2::{Digest, Sha256};
use std::fs::{self, DirBuilder, File, OpenOptions};
use std::io::{BufRead, BufReader, Read, Seek, SeekFrom};
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt, PermissionsExt};
use std::path::Path;
use std::time::Duration;

const LIMIT: usize = 128 * 1024;

pub struct Store(pub Connection);

#[derive(Deserialize)]
struct Manifest {
    schema_version: u32,
    producer_id: String,
    created_at: String,
    pi_version: Option<String>,
    producer_version: Option<String>,
    #[serde(default)]
    capabilities: Value,
}

#[derive(Deserialize, Serialize)]
pub struct Event {
    pub schema_version: u32,
    pub event_id: String,
    pub producer_id: String,
    pub sequence: i64,
    pub occurred_at: String,
    pub monotonic_ms: Option<u64>,
    #[serde(rename = "type")]
    pub kind: String,
    pub session_id: Option<String>,
    pub run_id: Option<String>,
    pub turn_id: Option<String>,
    pub task_id: Option<String>,
    pub phase: Option<String>,
    pub payload: Map<String, Value>,
}

fn private_directory(path: &Path) -> Result<()> {
    DirBuilder::new().mode(0o700).recursive(true).create(path)?;
    let metadata = path.symlink_metadata()?;
    if !metadata.is_dir() || metadata.permissions().mode() & 0o077 != 0 {
        bail!("journal root and consumer directory must be private directories (mode 0700)");
    }
    Ok(())
}

fn regular_file(path: &Path) -> Result<File> {
    let file = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(path)?;
    let metadata = file.metadata()?;
    if !metadata.is_file() || metadata.permissions().mode() & 0o077 != 0 {
        bail!("journal files must be private regular files");
    }
    Ok(file)
}

impl Store {
    pub fn open(root: &Path) -> Result<Self> {
        private_directory(root)?;
        let directory = root.join("consumer");
        private_directory(&directory)?;
        let path = directory.join("analytics.sqlite");
        let database = OpenOptions::new()
            .create(true)
            .read(true)
            .write(true)
            .mode(0o600)
            .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
            .open(&path)?;
        if !database.metadata()?.is_file() || database.metadata()?.mode() & 0o077 != 0 {
            bail!("analytics.sqlite must be a private regular file");
        }
        let mut connection = Connection::open(path)?;
        connection.busy_timeout(Duration::from_secs(8))?;
        connection.pragma_update(None, "journal_mode", "WAL")?;
        let tx = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let version: u32 = tx.pragma_query_value(None, "user_version", |row| row.get(0))?;
        if version > 1 {
            bail!("unsupported analytics schema {version}");
        }
        tx.execute_batch("
            CREATE TABLE IF NOT EXISTS producers (
                id TEXT PRIMARY KEY, created_at TEXT NOT NULL, pi_version TEXT, producer_version TEXT,
                capabilities TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS events (
                id TEXT PRIMARY KEY, producer TEXT NOT NULL, seq INTEGER NOT NULL,
                time TEXT NOT NULL, kind TEXT NOT NULL, task TEXT, run TEXT, session TEXT,
                hash BLOB NOT NULL, body TEXT NOT NULL,
                UNIQUE(producer, seq)
            );
            CREATE INDEX IF NOT EXISTS events_scope ON events (task, run, session);
            CREATE INDEX IF NOT EXISTS events_time ON events (time, producer, seq);
            CREATE TABLE IF NOT EXISTS offsets (
                producer TEXT NOT NULL, segment TEXT NOT NULL, offset INTEGER NOT NULL,
                device INTEGER NOT NULL, inode INTEGER NOT NULL, PRIMARY KEY(producer, segment)
            );
            CREATE TABLE IF NOT EXISTS event_conflicts (
                id TEXT NOT NULL, producer TEXT NOT NULL, seq INTEGER NOT NULL, PRIMARY KEY(id, producer, seq)
            );
            CREATE TABLE IF NOT EXISTS diagnostics (
                producer TEXT NOT NULL, segment TEXT NOT NULL, offset INTEGER NOT NULL,
                code TEXT NOT NULL, PRIMARY KEY(producer, segment, offset, code)
            );
            PRAGMA user_version = 1;
        ")?;
        tx.commit()?;
        Ok(Self(connection))
    }

    pub fn ingest(&mut self, root: &Path) -> Result<()> {
        let tx = self
            .0
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        scan(&tx, root)?;
        tx.commit()?;
        Ok(())
    }

    pub fn rebuild(&mut self, root: &Path) -> Result<()> {
        let tx = self
            .0
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        tx.execute_batch("DELETE FROM diagnostics; DELETE FROM event_conflicts; DELETE FROM offsets; DELETE FROM events; DELETE FROM producers;")?;
        scan(&tx, root)?;
        tx.commit()?;
        Ok(())
    }
}

fn diagnostic(
    tx: &Transaction,
    producer: &str,
    segment: &str,
    offset: u64,
    code: &str,
) -> Result<()> {
    tx.execute(
        "INSERT OR IGNORE INTO diagnostics VALUES (?1, ?2, ?3, ?4)",
        params![producer, segment, offset, code],
    )?;
    Ok(())
}

fn identifier(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 257
        && value
            .bytes()
            .next()
            .is_some_and(|b| b.is_ascii_alphanumeric())
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"_.:-".contains(&b))
}

fn safe_label(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 257
        && !value.contains("..")
        && !value.contains("//")
        && value
            .bytes()
            .next()
            .is_some_and(|b| b.is_ascii_alphanumeric())
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"_.:/+@-".contains(&b))
}

fn timestamp(value: &str) -> bool {
    let bytes = value.as_bytes();
    (bytes.len() == 20 || bytes.len() == 24)
        && bytes.last() == Some(&b'Z')
        && bytes
            .iter()
            .enumerate()
            .take(bytes.len() - 1)
            .all(|(i, b)| match i {
                4 | 7 => *b == b'-',
                10 => *b == b'T',
                13 | 16 => *b == b':',
                19 => *b == b'.',
                _ => b.is_ascii_digit(),
            })
}

fn scan(tx: &Transaction, root: &Path) -> Result<()> {
    let directory = root.join("producers");
    match directory.symlink_metadata() {
        Ok(meta) if meta.is_dir() && meta.mode() & 0o077 == 0 => {}
        Ok(_) => bail!("producers must be a private directory"),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error.into()),
    }
    for item in fs::read_dir(directory)? {
        let item = item?;
        let Ok(producer) = item.file_name().into_string() else {
            continue;
        };
        if !identifier(&producer) || !item.file_type()?.is_dir() {
            continue;
        }
        let manifest = item.path().join("manifest.json");
        if !manifest.exists() {
            continue;
        }
        let parsed = regular_file(&manifest).and_then(|f| {
            let mut data = Vec::new();
            f.take(16 * 1024).read_to_end(&mut data)?;
            Ok(serde_json::from_slice::<Manifest>(&data)?)
        });
        let Ok(manifest) = parsed else {
            diagnostic(tx, &producer, "", 0, "invalid_manifest")?;
            continue;
        };
        if manifest.schema_version != 1
            || manifest.producer_id != producer
            || !timestamp(&manifest.created_at)
        {
            diagnostic(tx, &producer, "", 0, "unsupported_manifest")?;
            continue;
        }
        let capabilities = fields(
            &manifest.capabilities,
            &[
                "context",
                "context_tool_diffs",
                "provider_payload",
                "transport_attempts",
                "tool_execution_duration",
                "skill_evidence",
                "compaction_usage",
                "pi_subagents_adapter",
            ],
        );
        tx.execute(
            "INSERT OR IGNORE INTO producers VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                producer,
                manifest.created_at,
                manifest.pi_version.filter(|s| safe_label(s)),
                manifest.producer_version.filter(|s| safe_label(s)),
                serde_json::to_string(&capabilities)?,
            ],
        )?;
        let mut segments = Vec::new();
        for child in fs::read_dir(item.path())? {
            let child = child?;
            let Ok(name) = child.file_name().into_string() else {
                continue;
            };
            let Some(number) = name
                .strip_prefix("events-")
                .and_then(|s| s.strip_suffix(".jsonl"))
            else {
                continue;
            };
            if number.len() >= 6
                && number.bytes().all(|b| b.is_ascii_digit())
                && child.file_type()?.is_file()
            {
                if let Ok(number) = number.parse::<u64>() {
                    segments.push((number, name, child.path()));
                }
            }
        }
        segments.sort();
        for (_, name, path) in segments {
            ingest_segment(tx, &producer, &name, &path)?;
        }
    }
    Ok(())
}

fn read_record(reader: &mut impl BufRead, record: &mut Vec<u8>) -> std::io::Result<(usize, bool)> {
    let mut total = 0_usize;
    loop {
        let buf = reader.fill_buf()?;
        if buf.is_empty() {
            return Ok((total, false));
        }
        let newline = buf.iter().position(|b| *b == b'\n');
        let length = newline.map_or(buf.len(), |n| n + 1);
        if total < LIMIT {
            record.extend_from_slice(&buf[..length.min(LIMIT - total)]);
        }
        reader.consume(length);
        total = total.saturating_add(length);
        if newline.is_some() {
            return Ok((total, true));
        }
    }
}

fn ingest_segment(tx: &Transaction, producer: &str, name: &str, path: &Path) -> Result<()> {
    let file = match regular_file(path) {
        Ok(file) => file,
        Err(_) => return diagnostic(tx, producer, name, 0, "segment_unreadable"),
    };
    let metadata = file.metadata()?;
    let device = metadata.dev();
    let inode = metadata.ino();
    let saved = tx
        .query_row(
            "SELECT offset, device, inode FROM offsets WHERE producer = ?1 AND segment = ?2",
            params![producer, name],
            |r| {
                Ok((
                    r.get::<_, u64>(0)?,
                    r.get::<_, u64>(1)?,
                    r.get::<_, u64>(2)?,
                ))
            },
        )
        .optional()?;
    let mut offset = saved.map_or(0, |row| row.0);
    if offset > metadata.len() || saved.is_some_and(|(_, dev, ino)| dev != device || ino != inode) {
        return diagnostic(
            tx,
            producer,
            name,
            offset,
            "segment_replaced_rebuild_required",
        );
    }
    tx.execute(
        "DELETE FROM diagnostics WHERE producer=?1 AND segment=?2 AND code='partial_record'",
        params![producer, name],
    )?;
    if offset == metadata.len() {
        return Ok(());
    }
    let mut reader = BufReader::new(file);
    reader.seek(SeekFrom::Start(offset))?;
    // Pin this scan to the length that was visible at open.
    let mut reader = reader.take(metadata.len() - offset);
    let mut data = Vec::new();
    loop {
        data.clear();
        let (bytes, complete) = read_record(&mut reader, &mut data)?;
        if bytes == 0 {
            break;
        }
        if !complete {
            diagnostic(tx, producer, name, offset, "partial_record")?;
            break;
        }
        if bytes > LIMIT {
            diagnostic(tx, producer, name, offset, "record_too_large")?;
        } else {
            ingest_record(tx, producer, name, offset, &data)?;
        }
        offset += bytes as u64;
    }
    tx.execute(
        "INSERT INTO offsets VALUES (?1, ?2, ?3, ?4, ?5)
        ON CONFLICT(producer, segment) DO UPDATE SET offset=excluded.offset",
        params![producer, name, offset, device, inode],
    )?;
    Ok(())
}

fn ingest_record(
    tx: &Transaction,
    producer: &str,
    segment: &str,
    offset: u64,
    data: &[u8],
) -> Result<()> {
    let Ok(mut event) = serde_json::from_slice::<Event>(data) else {
        return diagnostic(tx, producer, segment, offset, "invalid_record");
    };
    if event.schema_version != 1 {
        return diagnostic(tx, producer, segment, offset, "unsupported_event_version");
    }
    if event.producer_id != producer
        || event.sequence < 1
        || !timestamp(&event.occurred_at)
        || !identifier(&event.event_id)
        || !identifier(&event.kind)
        || [
            &event.session_id,
            &event.run_id,
            &event.turn_id,
            &event.task_id,
            &event.phase,
        ]
        .into_iter()
        .flatten()
        .any(|v| !identifier(v))
    {
        return diagnostic(tx, producer, segment, offset, "invalid_envelope");
    }
    let hash = Sha256::digest(data);
    let existing = tx
        .query_row(
            "SELECT hash FROM events WHERE id=?1 OR (producer=?2 AND seq=?3) LIMIT 1",
            params![event.event_id, producer, event.sequence],
            |r| r.get::<_, Vec<u8>>(0),
        )
        .optional()?;
    if let Some(existing) = existing {
        if existing.as_slice() != &hash[..] {
            // An ambiguous identity contributes nothing, regardless of which bytes arrived first.
            tx.execute(
                "INSERT OR IGNORE INTO event_conflicts SELECT id,producer,seq FROM events
                 WHERE id=?1 OR (producer=?2 AND seq=?3)",
                params![event.event_id, producer, event.sequence],
            )?;
            tx.execute(
                "DELETE FROM events WHERE id=?1 OR (producer=?2 AND seq=?3)",
                params![event.event_id, producer, event.sequence],
            )?;
            tx.execute(
                "INSERT OR IGNORE INTO event_conflicts VALUES (?1, ?2, ?3)",
                params![event.event_id, producer, event.sequence],
            )?;
            return diagnostic(tx, producer, segment, offset, "event_identity_conflict");
        }
        return Ok(());
    }
    let conflict: bool = tx.query_row(
        "SELECT EXISTS(SELECT 1 FROM event_conflicts WHERE id=?1 OR (producer=?2 AND seq=?3))",
        params![event.event_id, producer, event.sequence],
        |r| r.get(0),
    )?;
    if conflict {
        return diagnostic(tx, producer, segment, offset, "event_identity_conflict");
    }
    event.payload = payload(&event.kind, std::mem::take(&mut event.payload));
    let body = serde_json::to_string(&event).context("serialize validated event")?;
    tx.execute(
        "INSERT INTO events VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
        params![
            event.event_id,
            producer,
            event.sequence,
            event.occurred_at,
            event.kind,
            event.task_id,
            event.run_id,
            event.session_id,
            &hash[..],
            body
        ],
    )?;
    Ok(())
}

fn fields(value: &Value, allowed: &[&str]) -> Map<String, Value> {
    allowed
        .iter()
        .filter_map(|name| {
            let field = value.get(name)?;
            let safe = match field {
                Value::String(s) => safe_label(s),
                Value::Number(n) => n.as_u64().is_some_and(|n| n <= 9_007_199_254_740_991),
                Value::Bool(_) | Value::Null => true,
                _ => false,
            };
            safe.then(|| (name.to_string(), field.clone()))
        })
        .collect()
}

fn payload(kind: &str, raw: Map<String, Value>) -> Map<String, Value> {
    let raw = Value::Object(raw);
    let allowed: &[&str] = match kind {
        "producer.loss" => &["count"],
        "session.started" => &[
            "reason",
            "session_file_id",
            "parent_session_file_id",
            "workspace_id",
        ],
        "run.started" => &[
            "model",
            "provider",
            "context_limit_tokens",
            "attribution_source",
            "session_file_id",
            "workspace_id",
            "parent_run_id",
            "delegation_id",
        ],
        "run.finished" => &["duration_ms"],
        "turn.started" | "turn.finished" => &["index", "outcome"],
        "model.request" => &[
            "request_id",
            "model",
            "provider",
            "context_limit_tokens",
            "purpose",
        ],
        "model.selected" => &["model", "provider", "context_limit_tokens", "source"],
        "outcome.recorded" => &["kind", "status", "passed", "failed", "source"],
        "model.provider_boundary" => &["request_id", "stage"],
        "model.transcript" => &["request_id", "native_entry_id"],
        "model.usage" => &[
            "request_id",
            "model",
            "provider",
            "stop_reason",
            "native_message_timestamp_ms",
        ],
        "tool.requested" => &["call_id", "parent_call_id", "tool", "arguments_bytes"],
        "tool.transcript" => &["call_id", "native_message_timestamp_ms"],
        "tool.finished" => &[
            "call_id",
            "parent_call_id",
            "tool",
            "status",
            "domain_outcome",
            "duration_ms",
            "result_bytes",
            "result_estimated_tokens",
            "opaque_blocks",
        ],
        "context.snapshot" => &[
            "request_id",
            "stage",
            "estimator",
            "reported_message_count",
            "truncated",
            "lineage_id",
            "context_index",
            "compaction_generation",
            "unidentified_tool_results",
            "model",
            "provider",
            "context_limit_tokens",
        ],
        "skill.advertised" | "skill.selected" | "skill.loaded" => &[
            "id",
            "name",
            "source",
            "call_id",
            "evidence",
            "bytes",
            "estimated_tokens",
            "opaque_blocks",
        ],
        "compaction.started" | "compaction.finished" => &[
            "compaction_id",
            "reason",
            "status",
            "duration_ms",
            "tokens_before",
            "summary_estimated_tokens",
        ],
        "delegation.observed" | "delegation.link" => &[
            "child_session_file_id",
            "delegation_id",
            "tool_call_id",
            "evidence",
        ],
        _ => &[],
    };
    let mut safe = fields(&raw, allowed);
    let location_fields: &[&str] = match kind {
        "session.started" => &["workspace_name"],
        "session.workspace" => &[
            "repo_name",
            "worktree_name",
            "workspace_relative",
            "git_ref",
        ],
        _ => &[],
    };
    for name in location_fields {
        if let Some(label) = raw[*name].as_str().filter(|text| {
            !text.is_empty()
                && text.len() <= 128
                && !text.starts_with('/')
                && !text.split('/').any(|part| part == "..")
                && text
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b" ._/@+-".contains(&b))
        }) {
            safe.insert((*name).into(), Value::String(label.into()));
        }
    }
    if kind == "session.workspace" {
        for key in ["git_detached", "git_linked_worktree"] {
            if let Some(value) = raw[key].as_bool() {
                safe.insert(key.into(), Value::Bool(value));
            }
        }
    }
    if matches!(kind, "model.usage" | "compaction.finished") {
        let details = raw.get("usage").filter(|v| v.is_object()).map(|v| {
            fields(
                v,
                &[
                    "input_tokens",
                    "uncached_input_tokens",
                    "output_tokens",
                    "cache_read_tokens",
                    "cache_write_tokens",
                    "reasoning_tokens",
                    "cost_usd_micros",
                    "cost_kind",
                    "source",
                ],
            )
        });
        safe.insert("usage".into(), details.map_or(Value::Null, Value::Object));
    }
    if kind == "context.snapshot" {
        let occurrences = raw["occurrences"]
            .as_array()
            .into_iter()
            .flatten()
            .take(512)
            .map(|v| {
                Value::Object(fields(
                    v,
                    &[
                        "bucket",
                        "bytes",
                        "estimated_tokens",
                        "opaque_blocks",
                        "tool_call_id",
                        "skill_id",
                        "tool_result_id",
                        "tool_name",
                        "origin_run_id",
                        "text_fingerprint",
                    ],
                ))
            })
            .collect();
        safe.insert("occurrences".into(), Value::Array(occurrences));
    }
    safe
}
