#!/usr/bin/env python3
"""Create/read task context and replace one section with an optimistic concurrency check."""
import argparse
import hashlib
import os
from pathlib import Path
from string import Template
import tempfile

SECTIONS = ('identity', 'workspace', 'artifacts', 'decisions', 'continuation')

def digest(data):
    return hashlib.sha256(data).hexdigest()

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest='command', required=True)
    init = sub.add_parser('init')
    read = sub.add_parser('read')
    update = sub.add_parser('update')
    for command in (init, read, update):
        command.add_argument('--file', type=Path, required=True)
    for field in ('task-id', 'repository', 'worktree', 'branch', 'base', 'objective'):
        init.add_argument('--' + field, required=True)
    update.add_argument('--section', choices=SECTIONS, required=True)
    update.add_argument('--content-file', type=Path, required=True)
    update.add_argument('--expected-sha256', required=True)
    args = parser.parse_args()
    path = args.file.absolute()
    if path.is_symlink():
        raise ValueError('Refusing a symlink task record')
    if args.command == 'read':
        data = path.read_bytes()
        print('SHA256: ' + digest(data))
        print(data.decode('utf-8'), end='')
        return
    if args.command == 'init':
        values = {key: value for key, value in vars(args).items() if isinstance(value, str)}
        if any(not value.strip() or '\n' in value or '\r' in value or '<!--' in value for value in values.values()):
            raise ValueError('Initial fields must be nonempty single-line values without comment markers')
        values['task_directory'] = str(path.parent)
        template = Path(__file__).resolve().parents[1] / 'assets/task.md'
        data = Template(template.read_text()).substitute(values).encode()
        path.parent.mkdir(parents=True, exist_ok=True)
    else:
        data = None
    lock = path.with_name(path.name + '.lock')
    fd = os.open(lock, os.O_CREAT | os.O_EXCL | os.O_WRONLY, 0o600)
    temporary = None
    try:
        os.close(fd)
        if path.is_symlink():
            raise ValueError('Refusing a symlink task record')
        if args.command == 'init':
            # Exclusive creation never replaces an existing record.
            with path.open('xb') as target:
                target.write(data)
        else:
            original = path.read_bytes()
            if digest(original) != args.expected_sha256:
                raise ValueError('Record changed; reread and reconcile before updating')
            text = original.decode('utf-8')
            start = '<!-- dstack:' + args.section + ':start -->'
            end = '<!-- dstack:' + args.section + ':end -->'
            if text.count(start) != 1 or text.count(end) != 1:
                raise ValueError('Missing or duplicate section markers; preserve and edit the existing format deliberately')
            left = text.index(start) + len(start)
            right = text.index(end)
            if right < left:
                raise ValueError('Reversed section markers')
            content = args.content_file.read_text()
            if '<!-- dstack:' in content:
                raise ValueError('Section content cannot contain task-record markers')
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

if __name__ == '__main__':
    try:
        main()
    except (OSError, ValueError) as error:
        raise SystemExit(str(error))
