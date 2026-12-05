use serde_json::Value;
use std::collections::BTreeMap;
use std::fs::{self, File, OpenOptions};
use std::io::{BufRead, BufReader, Read, Seek};
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
use std::path::{Path, PathBuf};

const MAX_TRANSCRIPT_BYTES: usize = 32 * 1024 * 1024;
const MAX_SECTION_CHARS: usize = 16_384;
const MAX_ROWS_SCANNED: usize = 30_000;

pub struct Inspection {
    pub title: String,
    pub sections: Vec<(&'static str, String)>,
    pub selected: usize,
    pub scroll: u16,
}

impl Inspection {
    pub fn session(id: &str) -> Self {
        let mut view = Self::new(String::from("Pi session"), format!("Session ID   {id}"));
        match session_root()
            .ok_or("Pi's session directory is unavailable.")
            .and_then(|root| find_session(&root, id))
        {
            Ok((path, header, _)) => {
                view.sections.push(("Location", location(&path, &header)));
                view.selected = 1;
                view
            }
            Err(reason) => view.unavailable(reason),
        }
    }

    pub fn tool(call: &Value) -> Self {
        let call_id = call["call_id"].as_str().unwrap_or("");
        let tool = call["tool"].as_str().unwrap_or("");
        let mut view = Self::new(
            format!("Tool call · {tool}"),
            format!(
                "Status       {}\nCall ID      {}\nDuration     {} ms\nRequested    {}\nFinished     {}",
                label(&call["status"]), call_id, label(&call["finished"]["duration_ms"]),
                label(&call["requested_at"]), label(&call["finished_at"]),
            ),
        );
        let transcript = match open_session(call["session_id"].as_str()) {
            Ok(transcript) => transcript,
            Err(reason) => return view.unavailable(reason),
        };

        let matches = |entry: &Value| {
            let message = &entry["message"];
            message["role"] == "toolResult"
                && message["toolCallId"] == call_id
                && message["toolName"] == tool
        };
        let native_time = call["native_message_timestamp_ms"].as_u64();
        let finished_ms = call["finished_at"].as_str().and_then(crate::report::utc_ms);
        let requested_ms = call["requested_at"]
            .as_str()
            .and_then(crate::report::utc_ms);
        let result = one(transcript.entries.iter().filter(|entry| {
            if !matches(entry) {
                return false;
            }
            let Some(timestamp) = entry["message"]["timestamp"].as_u64() else {
                return false;
            };
            native_time.map_or_else(
                || finished_ms.is_some_and(|finished| timestamp.abs_diff(finished) <= 10_000),
                |native| native == timestamp,
            )
        }));
        let matching_call = |entry: &Value| find_call(entry, call_id, tool).is_some();
        let assistant = result
            .and_then(|entry| {
                transcript
                    .branch(entry)
                    .into_iter()
                    .rev()
                    .find(|entry| matching_call(entry))
            })
            .or_else(|| {
                one(transcript.entries.iter().filter(|entry| {
                    matching_call(entry)
                        && entry["timestamp"]
                            .as_str()
                            .and_then(crate::report::utc_ms)
                            .zip(requested_ms)
                            .is_some_and(|(native, requested)| native.abs_diff(requested) <= 10_000)
                }))
            });

        if result.is_none() && assistant.is_none() {
            return view.unavailable("Pi's saved transcript has no unique match for this tool call. Nested and unfinished calls can lack a transcript entry.");
        }
        view.sections.push((
            "Result",
            result.map_or_else(
                || String::from("Pi did not save a unique tool result."),
                |entry| message_text(&entry["message"]),
            ),
        ));
        view.sections.push((
            "Arguments",
            assistant
                .and_then(|entry| find_call(entry, call_id, tool))
                .map_or_else(
                    || String::from("Pi did not save the matching assistant tool request."),
                    |block| json_text(&block["arguments"]),
                ),
        ));
        view.sections.push((
            "Context",
            assistant.map_or_else(
                || String::from("The assistant message that initiated this call is unavailable."),
                |entry| transcript.context_before(entry),
            ),
        ));
        if let Some(assistant) = assistant {
            view.sections
                .push(("System", transcript.system_before(assistant)));
        }
        view.sections.push(("Location", transcript.location()));
        view.selected = 1;
        view
    }

    pub fn request(request: &Value) -> Self {
        let id = label(&request["request"]["request_id"]);
        let mut view = Self::new(
            String::from("Model request"),
            format!(
                "Request ID   {id}\nModel        {}\nProvider     {}\nStop reason  {}\n\n{}",
                label(&request["request"]["model"]),
                label(&request["request"]["provider"]),
                label(&request["result"]["stop_reason"]),
                json_text(&request["result"]["usage"]),
            ),
        );
        let transcript = match open_session(request["session_id"].as_str()) {
            Ok(transcript) => transcript,
            Err(reason) => return view.unavailable(reason),
        };
        let entry_id = request["native_entry_id"].as_str();
        let timestamp = request["result"]["native_message_timestamp_ms"].as_u64();
        if entry_id.is_none() && timestamp.is_none() {
            return view.unavailable("This request lacks a saved Pi response reference. New requests record it when Pi finalizes the response.");
        }
        let model = request["result"]["model"].as_str();
        let assistant = one(transcript.entries.iter().filter(|entry| {
            let message = &entry["message"];
            message["role"] == "assistant"
                && entry_id.map_or_else(
                    || {
                        timestamp.is_some()
                            && message["timestamp"].as_u64() == timestamp
                            && model.is_none_or(|model| message["model"].as_str() == Some(model))
                    },
                    |id| entry["id"].as_str() == Some(id),
                )
        }));
        let Some(assistant) = assistant else {
            return view
                .unavailable("Pi's saved transcript has no unique response for this request.");
        };
        view.sections
            .push(("Response", message_text(&assistant["message"])));
        view.sections
            .push(("Context", transcript.context_before(assistant)));
        view.sections
            .push(("System", transcript.system_before(assistant)));
        view.sections.push(("Location", transcript.location()));
        view.selected = 1;
        view
    }

    fn new(title: String, metadata: String) -> Self {
        Self {
            title,
            sections: vec![("Timing", clean(&metadata))],
            selected: 0,
            scroll: 0,
        }
    }

    fn unavailable(mut self, reason: &'static str) -> Self {
        self.sections.push(("Transcript", reason.into()));
        self.selected = 1;
        self
    }

    pub(super) fn select(&mut self, index: usize) {
        self.selected = index.min(self.sections.len() - 1);
        self.scroll = 0;
    }
}

fn label(value: &Value) -> String {
    if value.is_null() {
        String::from("—")
    } else if let Some(text) = value.as_str() {
        clean(text)
    } else {
        clean(&value.to_string())
    }
}

fn clean(value: &str) -> String {
    let mut characters = value.chars().filter(|c| {
        (*c == '\n' || *c == '\t' || !c.is_control())
            && !matches!(*c, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
    });
    let mut text: String = characters.by_ref().take(MAX_SECTION_CHARS).collect();
    if characters.next().is_some() {
        text.push_str("\n\n[Excerpt shortened]");
    }
    text.replace('\t', "    ")
}

fn json_text(value: &Value) -> String {
    if value.is_null() {
        return String::from("Unavailable");
    }
    clean(&serde_json::to_string_pretty(value).unwrap_or_default())
}

fn message_text(message: &Value) -> String {
    let mut parts = Vec::new();
    if let Some(error) = message["errorMessage"].as_str() {
        parts.push(format!("Error\n{}", clean(error)));
    }
    if let Some(content) = message["content"].as_str() {
        parts.push(clean(content));
    }
    if let Some(content) = message["content"].as_array() {
        for block in content {
            match block["type"].as_str() {
                Some("text") => {
                    if let Some(text) = block["text"].as_str() {
                        parts.push(clean(text));
                    }
                }
                Some("toolCall") => parts.push(format!(
                    "Tool request · {}\n{}",
                    label(&block["name"]),
                    json_text(&block["arguments"]),
                )),
                Some("image") => parts.push(String::from("[Image in native transcript]")),
                _ => {}
            }
        }
    }
    let text = clean(&parts.join("\n\n"));
    if text.trim().is_empty() {
        String::from("Pi recorded no displayable text.")
    } else {
        text
    }
}

fn find_call<'a>(entry: &'a Value, id: &str, tool: &str) -> Option<&'a Value> {
    let message = &entry["message"];
    if message["role"] != "assistant" {
        return None;
    }
    message["content"]
        .as_array()?
        .iter()
        .find(|block| block["type"] == "toolCall" && block["id"] == id && block["name"] == tool)
}

fn one<T>(mut rows: impl Iterator<Item = T>) -> Option<T> {
    let row = rows.next()?;
    rows.next().is_none().then_some(row)
}

struct Transcript {
    path: PathBuf,
    header: Value,
    entries: Vec<Value>,
}

impl Transcript {
    fn location(&self) -> String {
        location(&self.path, &self.header)
    }

    fn branch<'a>(&'a self, entry: &'a Value) -> Vec<&'a Value> {
        let index: BTreeMap<_, _> = self
            .entries
            .iter()
            .filter_map(|node| Some((node["id"].as_str()?, node)))
            .collect();
        let mut branch = Vec::new();
        let mut parent = entry["parentId"].as_str();
        while let Some(node) = parent.and_then(|id| index.get(id)) {
            if branch.len() >= index.len() {
                break;
            }
            branch.push(*node);
            parent = node["parentId"].as_str();
        }
        branch.reverse();
        branch
    }

    fn context_before(&self, assistant: &Value) -> String {
        let branch = self.branch(assistant);
        let compaction = branch
            .iter()
            .rposition(|entry| entry["type"] == "compaction");
        let first = compaction.map_or(0, |last| {
            let kept = branch[last]["firstKeptEntryId"].as_str();
            branch[..last]
                .iter()
                .position(|entry| kept.is_some() && entry["id"].as_str() == kept)
                .unwrap_or(last + 1)
        });
        let keep = branch[first..]
            .iter()
            .filter(|entry| entry["type"] == "message" && entry["message"]["role"] != "system");
        let mut messages: Vec<_> = keep
            .rev()
            .take(8)
            .map(|entry| {
                let message = &entry["message"];
                let content = message_text(message);
                format!(
                    "{}\n{}",
                    label(&message["role"]),
                    content.chars().take(3000).collect::<String>()
                )
            })
            .collect();
        messages.reverse();
        if let Some(index) = compaction {
            messages.insert(
                0,
                format!(
                    "Compaction summary\n{}",
                    branch[index]["summary"].as_str().unwrap_or("Unavailable")
                ),
            );
        }
        if messages.is_empty() {
            messages.push(String::from(
                "Pi recorded no earlier message excerpt on this branch.",
            ));
        }
        clean(&format!(
            "Recent messages from the saved Pi branch (up to eight, excluding the system prompt)\n\n{}",
            messages.join("\n\n"),
        ))
    }

    fn system_before(&self, assistant: &Value) -> String {
        let branch = self.branch(assistant);
        let checkpoint = branch
            .iter()
            .rposition(|entry| entry["type"] == "compaction" && entry["systemMessage"].is_object());
        let updates = branch[checkpoint.map_or(0, |i| i + 1)..]
            .iter()
            .filter(|entry| entry["message"]["role"] == "system")
            .map(|entry| &entry["message"]);
        let mut base = "";
        let mut sections = BTreeMap::new();
        for message in checkpoint
            .map(|i| &branch[i]["systemMessage"])
            .into_iter()
            .chain(updates)
        {
            if let Some(text) = message["content"].as_str().filter(|text| !text.is_empty()) {
                base = text;
            }
            if let Some(values) = message["sections"].as_object() {
                for (name, text) in values {
                    if let Some(text) = text.as_str() {
                        sections.insert(name.as_str(), text);
                    } else if text.is_null() {
                        sections.remove(name.as_str());
                    }
                }
            }
        }
        if base.is_empty() && sections.is_empty() {
            return String::from("Pi saved no system prompt text for this branch.");
        }
        let sections = sections
            .into_iter()
            .map(|(name, text)| format!("{name}\n{text}"))
            .collect::<Vec<_>>()
            .join("\n\n");
        clean(&format!(
            "System text saved by Pi (tool schemas omitted)\n\n{base}\n\n{sections}"
        ))
    }
}

fn location(path: &Path, header: &Value) -> String {
    clean(&format!(
        "Working directory\n{}\n\nPi session file\n{}",
        header["cwd"].as_str().unwrap_or("Unavailable"),
        path.display(),
    ))
}

fn session_root() -> Option<PathBuf> {
    if let Some(root) = std::env::var_os("PI_CODING_AGENT_SESSION_DIR").filter(|s| !s.is_empty()) {
        return Some(root.into());
    }
    let agent = std::env::var_os("PI_CODING_AGENT_DIR")
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .or_else(|| std::env::home_dir().map(|home| home.join(".pi/agent")))?;
    Some(agent.join("sessions"))
}

fn regular(path: &Path) -> std::io::Result<File> {
    let file = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(path)?;
    let metadata = file.metadata()?;
    // SAFETY: geteuid does not take pointers or mutate memory.
    let owner = unsafe { libc::geteuid() };
    if !metadata.is_file() || metadata.uid() != owner {
        return Err(std::io::Error::other("not an owned regular file"));
    }
    Ok(file)
}

fn find_session(root: &Path, id: &str) -> Result<(PathBuf, Value, File), &'static str> {
    let default_suffix = format!("_{id}.jsonl");
    let direct_name = format!("{id}.jsonl");
    let mut dirs = vec![(root.to_path_buf(), 0)];
    let mut found = None;
    let mut scanned = 0;
    while let Some((dir, depth)) = dirs.pop() {
        let Ok(rows) = fs::read_dir(dir) else {
            continue;
        };
        for entry in rows.flatten() {
            scanned += 1;
            if scanned > MAX_ROWS_SCANNED {
                return Err("Pi's session directory exceeded the inspection scan limit.");
            }
            let Ok(file_type) = entry.file_type() else {
                continue;
            };
            if file_type.is_dir() && depth < 12 {
                dirs.push((entry.path(), depth + 1));
                continue;
            }
            let name = entry.file_name();
            let Some(name) = name.to_str() else {
                continue;
            };
            if !file_type.is_file()
                || (name != "session.jsonl"
                    && name != direct_name
                    && !name.ends_with(&default_suffix))
            {
                continue;
            }
            let path = entry.path();
            let Ok(mut file) = regular(&path) else {
                continue;
            };
            let mut header_line = String::new();
            if BufReader::new(&file)
                .take(16 * 1024)
                .read_line(&mut header_line)
                .is_err()
            {
                continue;
            }
            let Ok(header) = serde_json::from_str::<Value>(&header_line) else {
                continue;
            };
            if header["type"] != "session" || header["id"] != id {
                continue;
            }
            if found.is_some() {
                return Err("More than one local Pi transcript has this session ID.");
            }
            file.rewind()
                .map_err(|_| "Unable to reopen the Pi transcript header.")?;
            found = Some((path, header, file));
        }
    }
    found.ok_or("No matching local Pi transcript. Check Pi's session directory or whether the session was saved.")
}

fn open_session(id: Option<&str>) -> Result<Transcript, &'static str> {
    let id = id
        .filter(|id| !id.is_empty())
        .ok_or("This observation has no Pi session ID.")?;
    let root = session_root().ok_or("Pi's session directory is unavailable.")?;
    let (path, header, mut file) = find_session(&root, id)?;
    let mut bytes = Vec::new();
    (&mut file)
        .take((MAX_TRANSCRIPT_BYTES + 1) as u64)
        .read_to_end(&mut bytes)
        .map_err(|_| "Unable to read the local Pi transcript.")?;
    if bytes.len() > MAX_TRANSCRIPT_BYTES {
        return Err("The Pi transcript exceeds the 32 MiB inspection limit.");
    }
    let entries = bytes
        .split_inclusive(|b| *b == b'\n')
        .skip(1)
        .filter(|line| line.ends_with(b"\n"))
        .filter_map(|line| serde_json::from_slice(line).ok())
        .collect();
    Ok(Transcript {
        path,
        header,
        entries,
    })
}
