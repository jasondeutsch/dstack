#!/usr/bin/env python3
"""Create, read, and update the Markdown task manifest."""
import argparse
from datetime import datetime, timezone
import hashlib
import os
from pathlib import Path
import re
from string import Template
import tempfile
import time

SECTIONS = ('identity', 'workspace', 'artifacts', 'decisions', 'continuation')
SLUG = r'[a-z0-9]+(?:-[a-z0-9]+)*'
ORDERED_ID = re.compile(rf'(\d{{8}}T\d{{6}}\.\d{{3}}Z)-(\d{{4}})--{SLUG}')

def digest(data):
    return hashlib.sha256(data).hexdigest()


def utc_now():
    return datetime.now(timezone.utc)


def utc_text(value):
    return value.isoformat(timespec='milliseconds').replace('+00:00', 'Z')


def check_line(value):
    if not value.strip() or any(marker in value for marker in ('\n', '\r', '<!--')):
        raise ValueError('Task fields must be nonempty single-line values without comment markers')


def reserve_directory(worktree, slug):
    """Serialize allocation across slugs and retain ordering if the clock moves backward."""
    root = worktree.resolve(strict=True) / '.tasks'
    root.mkdir(exist_ok=True)
    if root.is_symlink():
        raise ValueError('The default .tasks directory must reside in the worktree')
    lock = root / '.task-id.lock'
    deadline = time.monotonic() + 5
    while True:
        try:
            fd = os.open(lock, os.O_CREAT | os.O_EXCL | os.O_WRONLY, 0o600)
            break
        except FileExistsError:
            if time.monotonic() >= deadline:
                raise ValueError(f'Task ID allocation is locked: {lock}') from None
            time.sleep(0.02)
    try:
        os.close(fd)
        now = utc_now()
        timestamp = now.strftime('%Y%m%dT%H%M%S.') + f'{now.microsecond // 1000:03d}Z'
        previous = max(
            (match.groups() for child in root.iterdir() if (match := ORDERED_ID.fullmatch(child.name))),
            default=None,
        )
        sequence = 0
        if previous and previous[0] >= timestamp:
            timestamp, last_sequence = previous
            sequence = int(last_sequence) + 1
        if sequence > 9999:
            raise ValueError('Task ID sequence exhausted for the current timestamp')
        directory = root / f'{timestamp}-{sequence:04d}--{slug}'
        directory.mkdir()
        return directory, now
    finally:
        lock.unlink()


def section_range(text, section):
    start = f'<!-- dstack:{section}:start -->'
    end = f'<!-- dstack:{section}:end -->'
    if text.count(start) != 1 or text.count(end) != 1:
        raise ValueError('Missing or duplicate section markers; preserve and edit the existing format deliberately')
    left = text.index(start) + len(start)
    right = text.index(end)
    if right < left:
        raise ValueError('Reversed section markers')
    return left, right


def append_decision(content, args):
    fields = (args.decision, args.source, args.scope, args.artifact, args.supersedes)
    for value in fields:
        if value is not None:
            check_line(value)
    entries = re.findall(r'^- D-(\d+) \| ', content, re.M)
    if args.supersedes and args.supersedes not in {f'D-{entry}' for entry in entries}:
        raise ValueError('Superseded decision must refer to an existing decision ID')
    next_id = max(map(int, entries), default=0) + 1
    lines = [
        f'- D-{next_id:03d} | {utc_text(utc_now())} | {args.decision}',
        f'  - Source: {args.source}',
        f'  - Scope: {args.scope}',
    ]
    if args.artifact:
        lines.append(f'  - Artifact/revision: {args.artifact}')
    if args.supersedes:
        lines.append(f'  - Supersedes: {args.supersedes}')
    return content.rstrip() + '\n\n' + '\n'.join(lines)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest='command', required=True)
    init = sub.add_parser('init')
    read = sub.add_parser('read')
    update = sub.add_parser('update')
    decision = sub.add_parser('append-decision')
    for command in (read, update, decision):
        command.add_argument('--file', type=Path, required=True)
    location = init.add_mutually_exclusive_group(required=True)
    location.add_argument('--slug', help='Allocate an ordered ID under the worktree .tasks directory')
    location.add_argument('--file', type=Path, help='Use a project-designated record path')
    init.add_argument('--task-id', help='Explicit ID for a project-designated record')
    init.add_argument('--ticket')
    for field in ('repository', 'worktree', 'branch', 'base', 'objective'):
        init.add_argument('--' + field, required=True)
    update.add_argument('--section', choices=SECTIONS, required=True)
    update.add_argument('--content-file', type=Path, required=True)
    update.add_argument('--expected-sha256', required=True)
    decision.add_argument('--expected-sha256', required=True)
    for field in ('decision', 'source', 'scope'):
        decision.add_argument('--' + field, required=True)
    decision.add_argument('--artifact')
    decision.add_argument('--supersedes')
    args = parser.parse_args()
    if args.command == 'init':
        initialize(args, parser)
        return

    path = args.file.absolute()
    if path.is_symlink():
        raise ValueError('Refusing a symlink task record')
    if args.command == 'read':
        data = path.read_bytes()
        print('SHA256: ' + digest(data))
        print(data.decode('utf-8'), end='')
        return
    lock = path.with_name(path.name + '.lock')
    fd = os.open(lock, os.O_CREAT | os.O_EXCL | os.O_WRONLY, 0o600)
    temporary = None
    try:
        os.close(fd)
        if path.is_symlink():
            raise ValueError('Refusing a symlink task record')
        original = path.read_bytes()
        if digest(original) != args.expected_sha256:
            raise ValueError('Record changed; reread and reconcile before updating')
        text = original.decode('utf-8')
        section = 'decisions' if args.command == 'append-decision' else args.section
        left, right = section_range(text, section)
        if args.command == 'append-decision':
            content = append_decision(text[left:right], args).strip('\n')
        else:
            content = args.content_file.read_text()
            if '<!-- dstack:' in content:
                raise ValueError('Section content cannot contain task-record markers')
            if section == 'decisions' and re.search(r'^- D-\d+ \| ', text[left:right], re.M):
                raise ValueError('Use append-decision to preserve the recorded decision history')
            if section == 'identity':
                for field in ('ID', 'Created (UTC)'):
                    pattern = rf'^- {re.escape(field)}: .+$'
                    recorded = re.findall(pattern, text[left:right], re.M)
                    if recorded and recorded != re.findall(pattern, content, re.M):
                        raise ValueError(f'Task identity field is immutable: {field}')
        data = (text[:left] + '\n' + content.rstrip() + '\n' + text[right:]).encode()
        with tempfile.NamedTemporaryFile(dir=path.parent, delete=False) as target:
            temporary = Path(target.name)
            target.write(data)
        os.chmod(temporary, path.stat().st_mode & 0o777)
        os.replace(temporary, path)
        print('SHA256: ' + digest(data))
        print('Task record: ' + str(path))
    finally:
        if temporary is not None:
            temporary.unlink(missing_ok=True)
        lock.unlink()


def initialize(args, parser):
    if bool(args.file) != bool(args.task_id):
        parser.error('Use --slug for a new default record or --file with --task-id for a designated record')
    if args.slug is not None and (len(args.slug) > 80 or not re.fullmatch(SLUG, args.slug)):
        parser.error('--slug must be at most 80 lowercase letters, digits, or single hyphen separators')
    values = {key: value for key, value in vars(args).items() if isinstance(value, str)}
    for value in values.values():
        check_line(value)
    template = Template((Path(__file__).resolve().parents[1] / 'assets/task.md').read_text())
    if args.file:
        path = args.file.absolute()
        now = utc_now()
        path.parent.mkdir(parents=True, exist_ok=True)
    else:
        directory, now = reserve_directory(Path(args.worktree), args.slug)
        path = directory / 'task.md'
        values['task_id'] = directory.name
        values['worktree'] = str(directory.parent.parent)
    values['task_directory'] = str(path.parent)
    values['created_at'] = utc_text(now)
    values['ticket'] = args.ticket or 'None recorded.'
    data = template.substitute(values).encode()
    # Exclusive creation preserves any existing record and refuses a symlink target.
    with path.open('xb') as target:
        target.write(data)
    print('Task ID: ' + values['task_id'])
    print('Task record: ' + str(path))
    print('SHA256: ' + digest(data))


if __name__ == '__main__':
    try:
        main()
    except (OSError, ValueError) as error:
        raise SystemExit(str(error))
