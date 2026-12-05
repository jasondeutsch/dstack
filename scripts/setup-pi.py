#!/usr/bin/env python3
"""Add dstack configuration to Pi without replacing existing settings."""

import sys

# The preview only reads files, even when standard-library caches are absent.
sys.dont_write_bytecode = True

import argparse
from dataclasses import dataclass
import glob
import json
import os
from pathlib import Path
import re
import stat
import tempfile


ROOT = Path(__file__).resolve().parents[1]


def unique_object(pairs):
    result = {}
    for key, value in pairs:
        if key in result:
            raise ValueError("duplicate JSON key")
        result[key] = value
    return result


def invalid_constant(value):
    raise ValueError(f"invalid JSON constant: {value}")


def read_bytes(path):
    try:
        return path.read_bytes()
    except FileNotFoundError:
        return None


def read_object(path, contents):
    if contents is None:
        return {}
    try:
        value = json.loads(contents, object_pairs_hook=unique_object, parse_constant=invalid_constant)
    except ValueError as error:
        raise ValueError(f"{path}: invalid or ambiguous JSON") from error
    if not isinstance(value, dict):
        raise ValueError(f"{path}: expected a JSON object")
    return value


@dataclass
class Document:
    path: Path
    config_path: Path
    original: bytes | None
    data: dict
    additions: list

    @classmethod
    def load(cls, path):
        target = path.resolve()
        original = read_bytes(target)
        return cls(target, path, original, read_object(target, original), [])

    @property
    def directory(self):
        return self.config_path.parent

    def get(self, key, kind):
        value = self.data.get(key, kind())
        if not isinstance(value, kind):
            raise ValueError(f"{self.path}: {key} must be a JSON {kind.__name__}")
        return value

    def append_package(self, entry):
        self.data.setdefault("packages", []).append(entry)
        self.additions.append(("packages[]", entry))

    def add_linear(self, entry):
        self.data.setdefault("mcpServers", {})["linear"] = entry
        self.additions.append(("mcpServers.linear", entry))

    def check_snapshot(self):
        if self.config_path.resolve() != self.path or read_bytes(self.path) != self.original:
            raise ValueError(f"{self.path}: changed during setup; rerun the preview")

    def write(self):
        self.path.parent.mkdir(parents=True, exist_ok=True)
        mode = stat.S_IMODE(self.path.stat().st_mode) if self.original is not None else 0o600
        with tempfile.NamedTemporaryFile(dir=self.path.parent, delete=False) as output:
            temporary = Path(output.name)
            try:
                os.fchmod(output.fileno(), mode)
                output.write((json.dumps(self.data, indent=2, ensure_ascii=False) + "\n").encode())
                output.close()
                self.check_snapshot()
                temporary.replace(self.path)
            finally:
                temporary.unlink(missing_ok=True)


def package_source(entry, path):
    source = entry.get("source") if isinstance(entry, dict) else entry
    if not isinstance(source, str) or not source:
        raise ValueError(f"{path}: each package must have a nonempty source")
    return source


def npm_name(source):
    if not source.startswith("npm:"):
        return None
    package = source[4:]
    return package[:1] + package[1:].split("@", 1)[0]


def local_path(value, directory):
    return (directory / Path(value).expanduser()).resolve()


def package_root(source, directory):
    if name := npm_name(source):
        path = directory / "npm/node_modules" / name
    elif source.startswith(("git:", "http:", "https:", "ssh:", "git@")):
        return None
    else:
        path = local_path(source, directory)
    return path.resolve() if path.exists() else None


def prompt_names(directory, patterns):
    names = set()
    for pattern in patterns:
        if not isinstance(pattern, str) or not pattern or pattern.startswith(("!", "-")):
            continue
        expanded = Path(pattern.removeprefix("+")).expanduser()
        for match in glob.iglob(str(directory / expanded), recursive=True):
            path = Path(match)
            if path.is_dir():
                names.update(file.stem for file in path.glob("*.md") if file.is_file())
            elif path.is_file() and path.suffix == ".md":
                names.add(path.stem)
    return names


def existing_prompts(settings, packages):
    names = set()
    unknown = 0
    for document in settings:
        directory = document.directory
        names.update(prompt_names(directory, ["prompts", *document.get("prompts", list)]))
    for config, entry, source in packages:
        if isinstance(entry, dict) and entry.get("prompts") == []:
            continue
        package = package_root(source, config.directory)
        if package is None:
            unknown += 1
            continue
        if package.is_dir():
            try:
                manifest = Document.load(package / "package.json").data
                pi = manifest.get("pi", {})
                if not isinstance(pi, dict):
                    raise ValueError("invalid Pi package manifest")
                patterns = pi.get("prompts", []) if "pi" in manifest else ["prompts"]
                if not isinstance(patterns, list):
                    raise ValueError("invalid Pi package prompt list")
                names.update(prompt_names(package, patterns))
            except (OSError, ValueError):
                unknown += 1
    return names, unknown


def is_dstack(source, directory):
    if re.fullmatch(r"(?:git:)?(?:https?://|ssh://git@|git@)?github\.com[:/]jasondeutsch/(?:dstack|eng-stack)(?:\.git)?(?:@[^\s]+)?/?", source):
        return True
    package = package_root(source, directory)
    if package == ROOT:
        return True
    if package is not None and package.is_dir():
        try:
            return Document.load(package / "package.json").data.get("name") == "dstack"
        except (OSError, ValueError):
            return False
    return False


def package_matches(source, name):
    if npm_name(source) == name:
        return True
    last_segment = source.rstrip("/").rsplit("/", 1)[-1]
    return last_segment.split("@", 1)[0].removesuffix(".git") == name


def plan(args):
    agent_dir = Path(os.environ.get("PI_CODING_AGENT_DIR") or "~/.pi/agent").expanduser()
    project = args.project_dir.expanduser().resolve()
    if not project.is_dir():
        raise ValueError(f"{project}: project directory does not exist")
    directories = [agent_dir, project / ".pi"]
    index = int(args.scope == "project")
    settings = [Document.load(directory / "settings.json") for directory in directories]
    packages = [
        (document, entry, package_source(entry, document.path))
        for document in settings
        for entry in document.get("packages", list)
    ]
    notes = []
    dstack = next(
        (document for document, _, source in reversed(packages) if is_dstack(source, document.directory)),
        None,
    )
    if dstack:
        notes.append(f"dstack: keep the existing registration in {dstack.path}, including its filters.")
    else:
        paths = json.loads((ROOT / "package.json").read_bytes())["pi"]["prompts"]
        occupied, unknown = existing_prompts(settings, packages)
        kept = [path for path in paths if Path(path).stem not in occupied and not unknown]
        registration = str(ROOT)
        if kept != paths:
            registration = {"source": str(ROOT), "prompts": [path.removeprefix("./") for path in kept]}
        settings[index].append_package(registration)
        notes.append("dstack: configured to load the SDLC extension and skills.")
        for path in paths:
            command = Path(path).stem
            if command in occupied:
                notes.append(f"/{command}: preserve the existing prompt.")
            elif unknown:
                notes.append(f"/{command}: skip because {unknown} existing package(s) could not be inspected.")
            else:
                notes.append(f"/{command}: configured from dstack.")

    if args.with_subagents:
        backend = json.loads((ROOT / "pi/config/sdlc.json").read_bytes())["delegation"]
        backend_name = backend["package"]
        existing = next(
            ((document, source) for document, _, source in reversed(packages) if
             package_matches(source, backend_name) or package_matches(source, "persistent-subagents")),
            None,
        )
        if existing:
            document, source = existing
            note = f"Delegation: keep the existing backend registration in {document.path}."
            if source != backend["source"]:
                note += f" It differs from the suggested {backend['source']}."
            notes.append(note)
        else:
            settings[index].append_package(backend["source"])
            notes.append(f"pi-subagents: configured as {backend['source']}. Pi resolves it at startup.")

    documents = list(settings)
    if args.with_linear:
        mcp = [Document.load(directory / "mcp.json") for directory in directories]
        servers = [(document, document.get("mcpServers", dict)) for document in mcp]
        existing = next(((document, entries["linear"]) for document, entries in reversed(servers)
                         if "linear" in entries), None)
        linear = json.loads((ROOT / "pi/config/linear-mcp.json").read_bytes())["mcpServers"]["linear"]
        if existing:
            document, entry = existing
            note = f"Linear: keep the existing entry in {document.path}."
            if not isinstance(entry, dict) or entry.get("url") != linear["url"]:
                note += " Its endpoint differs from the suggested read-only endpoint."
            elif entry.get("enabled") is False:
                note += " It is disabled."
            notes.append(note)
        else:
            mcp[index].add_linear(linear)
            notes.append("Linear: configured with the read-only endpoint. Sign in through Pi when ready.")
        documents.extend(mcp)
    if index:
        notes.append("Pi loads project settings after trust is granted.")
    return documents, notes


def report(documents, notes, dry_run):
    changes = [document for document in documents if document.additions]
    for document in changes:
        action = "create" if document.original is None else "update"
        label = f"Would {action}" if dry_run else {"create": "Created", "update": "Updated"}[action]
        print(f"{label} {document.path}")
        if document.original is None:
            print(json.dumps(document.data, indent=2, ensure_ascii=False))
        else:
            for key, value in document.additions:
                print(f"  + {key}: {json.dumps(value, ensure_ascii=False)}")
            print("  Existing values retained.")
    print("\nResulting Pi configuration for this project:")
    for note in notes:
        print(f"  {note}")
    if dry_run:
        print(f"\nFiles that would change: {len(changes)}. No files written.")
    elif not changes:
        print("\nPi configuration already matches the requested setup.")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--dry-run", action="store_true", help="print the plan without writing files")
    parser.add_argument("--scope", choices=("personal", "project"), default="personal")
    parser.add_argument("--project-dir", type=Path, default=Path.cwd(), help="project directory (default: current directory)")
    parser.add_argument("--with-subagents", action="store_true", help="register the reviewed pi-subagents release")
    parser.add_argument("--with-linear", action="store_true", help="add the read-only Linear MCP entry")
    args = parser.parse_args()
    applied = []
    try:
        documents, notes = plan(args)
        if not args.dry_run:
            for document in documents:
                document.check_snapshot()
            for document in documents:
                if document.additions:
                    document.write()
                    applied.append(document.path)
        report(documents, notes, args.dry_run)
    except (OSError, RuntimeError, ValueError) as error:
        print(f"setup-pi: {error}", file=sys.stderr)
        if applied:
            print(f"Already updated: {', '.join(map(str, applied))}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
