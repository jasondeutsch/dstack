mod context_diff;
mod journal;
mod live;
mod report;

use anyhow::{bail, Context, Result};
use std::collections::BTreeMap;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

const HELP: &str = "\
pi-observe [--root PATH] COMMAND
  live [--task ID | --run ID | --session ID | --workspace ID]
  tasks
  report [--task ID | --run ID | --session ID | --workspace ID]
         [--format json|html|both] [--output FILE | --output-dir DIR] [--force]
  doctor
  rebuild
Use PI_OBSERVE_ROOT to share a journal root with the Pi extension.";

fn default_root() -> Result<PathBuf> {
    if let Some(root) = std::env::var_os("PI_OBSERVE_ROOT").filter(|v| !v.is_empty()) {
        return Ok(root.into());
    }
    if let Some(state) = std::env::var_os("XDG_STATE_HOME").filter(|v| !v.is_empty()) {
        return Ok(PathBuf::from(state).join("pi-observe"));
    }
    Ok(
        PathBuf::from(std::env::var_os("HOME").context("set PI_OBSERVE_ROOT or HOME")?)
            .join(".local/state/pi-observe"),
    )
}

fn atomic_write(path: &Path, bytes: &[u8], force: bool) -> Result<()> {
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let mut temporary = tempfile::NamedTempFile::new_in(parent)?;
    temporary.write_all(bytes)?;
    temporary.as_file().sync_all()?;
    let result = if force {
        temporary.persist(path)
    } else {
        temporary.persist_noclobber(path)
    };
    result.with_context(|| format!("could not publish {}", path.display()))?;
    Ok(())
}

fn run() -> Result<()> {
    let mut arguments = std::env::args().skip(1);
    let mut command = None;
    let mut options = BTreeMap::new();
    let mut force = false;
    while let Some(arg) = arguments.next() {
        match arg.as_str() {
            "--help" | "-h" => {
                println!("{HELP}");
                return Ok(());
            }
            "--version" | "-V" => {
                println!("pi-observe {}", env!("CARGO_PKG_VERSION"));
                return Ok(());
            }
            "--force" if !force => force = true,
            "--root" | "--task" | "--run" | "--session" | "--workspace" | "--format"
            | "--output" | "--output-dir" => {
                let value = arguments
                    .next()
                    .filter(|v| !v.starts_with("--"))
                    .with_context(|| format!("missing value for {arg}"))?;
                if options.insert(arg, value).is_some() {
                    bail!("duplicate option");
                }
            }
            "live" | "tasks" | "report" | "doctor" | "rebuild" if command.is_none() => {
                command = Some(arg)
            }
            _ => bail!("unrecognized command or option. See --help"),
        }
    }
    let Some(command) = command else {
        println!("{HELP}");
        return Ok(());
    };
    let root = options
        .remove("--root")
        .map(PathBuf::from)
        .map_or_else(default_root, Ok)?;
    let selected: Vec<_> = ["--task", "--run", "--session", "--workspace"]
        .into_iter()
        .filter_map(|key| {
            options
                .remove(key)
                .map(|value| (key.trim_start_matches("--"), value))
        })
        .collect();
    if selected.len() > 1
        || (!selected.is_empty() && !matches!(command.as_str(), "report" | "live"))
    {
        bail!("provide at most one scope selector for live or report");
    }
    let scope = selected.into_iter().next();
    let format_option = options.remove("--format");
    let has_format = format_option.is_some();
    let format = format_option.unwrap_or_else(|| "json".into());
    let output = options.remove("--output").map(PathBuf::from);
    let directory = options.remove("--output-dir").map(PathBuf::from);
    if !options.is_empty()
        || (command != "report" && (force || has_format || output.is_some() || directory.is_some()))
    {
        bail!("report output options require the report command");
    }
    if command == "report"
        && (!matches!(format.as_str(), "json" | "html" | "both")
            || (format == "both" && (directory.is_none() || output.is_some()))
            || (format != "both" && directory.is_some())
            || (force && output.is_none() && directory.is_none()))
    {
        bail!("choose json or html with optional --output, or both with --output-dir");
    }

    let mut store = journal::Store::open(&root)?;
    if command == "live" {
        return live::run(&root, &mut store, scope.as_ref());
    }
    if command == "rebuild" {
        store.rebuild(&root)?;
        println!("Rebuilt analytics from journals");
        return Ok(());
    }
    store.ingest(&root)?;
    let snapshot = report::snapshot(&mut store, scope.as_ref())?;
    match command.as_str() {
        "doctor" => println!(
            "{}",
            serde_json::to_string_pretty(&snapshot["diagnostics"])?
        ),
        "tasks" => println!("{}", serde_json::to_string_pretty(&snapshot["tasks"])?),
        "report" => {
            if let Some(directory) = directory {
                let html = directory.join("report.html");
                let json = directory.join("report.json");
                if !force && (html.symlink_metadata().is_ok() || json.symlink_metadata().is_ok()) {
                    bail!("one or both reports already exist");
                }
                let document = report::html(&snapshot);
                let mut data = serde_json::to_vec_pretty(&snapshot)?;
                data.push(b'\n');
                atomic_write(&html, document.as_bytes(), force)?;
                atomic_write(&json, &data, force)?;
            } else {
                let data = if format == "html" {
                    report::html(&snapshot)
                } else {
                    serde_json::to_string_pretty(&snapshot)? + "\n"
                };
                if let Some(path) = output {
                    atomic_write(&path, data.as_bytes(), force)?;
                } else {
                    io::stdout().lock().write_all(data.as_bytes())?;
                }
            }
        }
        _ => unreachable!(),
    }
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("pi-observe: {error:#}");
        std::process::exit(1);
    }
}
