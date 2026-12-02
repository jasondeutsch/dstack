#!/usr/bin/env python3
"""Prepare comparable Git workspaces and capture their changes. No agent lifecycle management."""
from __future__ import annotations
import argparse
from datetime import datetime, timezone
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import uuid


def git(repo: Path, *args: str, env: dict | None = None) -> bytes:
    result = subprocess.run(['git', '-C', str(repo), *args], env={**os.environ, 'GIT_OPTIONAL_LOCKS': '0', **(env or {})}, stdout=subprocess.PIPE, stderr=subprocess.PIPE, timeout=120)
    if result.returncode:
        raise ValueError(result.stderr.decode(errors='replace').strip() or 'Git command failed')
    return result.stdout


def stamp() -> str:
    return datetime.now(timezone.utc).isoformat()


def write_json(path: Path, value: dict) -> None:
    with path.open('x', encoding='utf-8') as output:
        json.dump(value, output, indent=2)
        output.write('\n')


def replace_json(path: Path, value: dict) -> None:
    temporary = path.with_name(path.name + '.' + uuid.uuid4().hex + '.tmp')
    write_json(temporary, value)
    temporary.replace(path)


def snapshot(repo: Path, base: str, temporary_dir: Path) -> str:
    fd, filename = tempfile.mkstemp(prefix='index-', dir=temporary_dir)
    os.close(fd)
    index = Path(filename)
    index.unlink()  # Git needs an absent index, not an empty index file.
    env = {'GIT_INDEX_FILE': str(index)}
    try:
        git(repo, 'read-tree', base, env=env)
        git(repo, 'add', '-A', '--', '.', env=env)
        return git(repo, 'write-tree', env=env).decode().strip()
    finally:
        index.unlink(missing_ok=True)
        index.with_name(index.name + '.lock').unlink(missing_ok=True)


def root_of(repo: Path) -> Path:
    return Path(os.fsdecode(git(repo, 'rev-parse', '--show-toplevel')).strip()).resolve()


def common_dir(repo: Path) -> Path:
    return (repo / os.fsdecode(git(repo, 'rev-parse', '--git-common-dir')).strip()).resolve()


def prepare(args) -> dict:
    repo = root_of(args.repo.resolve(strict=True))
    base = git(repo, 'rev-parse', '--verify', '--end-of-options', args.base + '^{commit}').decode().strip()
    members = args.members
    if not members or len(set(members)) != len(members):
        raise ValueError('Provide distinct member names')
    if any(not re.fullmatch(r'[a-z][a-z0-9-]{0,47}', name) for name in members):
        raise ValueError('Member names must start with a letter and contain lowercase letters, digits, or hyphens (maximum 48 characters)')
    run = args.run_dir.resolve()
    if run.exists():
        raise ValueError('Run directory already exists; select a new path. No workspaces were adopted or replaced.')
    if run == repo or repo in run.parents or common_dir(repo) == run or common_dir(repo) in run.parents:
        raise ValueError('Run directory must be outside the source worktree and Git metadata directory')
    dirty = bool(git(repo, 'status', '--porcelain', '--untracked-files=all'))
    if args.snapshot and base != git(repo, 'rev-parse', 'HEAD').decode().strip():
        raise ValueError('--snapshot requires --base HEAD (or a ref resolving to the current HEAD)')
    if dirty and not args.snapshot and not args.committed_only:
        raise ValueError('Source has local changes. Use --snapshot to include its working files, or --committed-only to explicitly use only the named commit.')
    run.mkdir(parents=True, exist_ok=False)
    record = {'version': 1, 'kind': args.kind, 'created_at': stamp(), 'source': str(repo), 'git_common_dir': str(common_dir(repo)), 'source_head': git(repo, 'rev-parse', 'HEAD').decode().strip(), 'base': base, 'includes_working_files': bool(args.snapshot), 'ignored_files_included': False, 'members': []}
    manifest = run / 'workset.json'
    write_json(manifest, record)
    try:
        if args.snapshot:
            tree = snapshot(repo, base, run)
            # A private snapshot object: no source branch, HEAD, worktree, or real index is changed.
            base = git(repo, '-c', 'user.name=SDLC workspace snapshot', '-c', 'user.email=snapshot@invalid.example', 'commit-tree', tree, '-p', base, '-m', 'SDLC working-file baseline').decode().strip()
            record['base'] = base
        (run / 'worktrees').mkdir()
        (run / 'reports').mkdir()
        run_id = uuid.uuid4().hex[:12]
        for name in members:
            path = run / 'worktrees' / name
            branch = f'sdlc-{args.kind}/{run_id}/{name}'
            git(repo, 'worktree', 'add', '-b', branch, str(path), base)
            record['members'].append({'name': name, 'cwd': str(path), 'branch': branch, 'report': str(run / 'reports' / (name + '.md'))})
            replace_json(manifest, record)
        record['setup_complete'] = True
        replace_json(manifest, record)
        return {'manifest': str(manifest), **record}
    except Exception as error:
        record['setup_complete'] = False
        record['setup_error'] = str(error)
        replace_json(manifest, record)
        raise ValueError(f'{error}. Partial setup is preserved for inspection at {manifest}; no worktrees were deleted.') from error


def load(run_dir: Path) -> tuple[Path, dict]:
    run = run_dir.resolve(strict=True)
    record = json.loads((run / 'workset.json').read_text())
    if record.get('version') != 1:
        raise ValueError('Unsupported workset record')
    if not record.get('setup_complete'):
        raise ValueError('Workspace setup was incomplete; inspect workset.json before proceeding')
    return run, record


def inspect_member(run: Path, record: dict, member: dict) -> dict:
    name = member['name']
    if not re.fullmatch(r'[a-z][a-z0-9-]{0,47}', name):
        raise ValueError('Invalid member name in workset record')
    slot = run / 'worktrees' / name
    if slot.is_symlink():
        raise ValueError(f'Workspace path was replaced by a symlink: {name}')
    expected = slot.resolve(strict=True)
    cwd = Path(member['cwd']).resolve(strict=True)
    if cwd != expected or root_of(cwd) != cwd or common_dir(cwd) != Path(record['git_common_dir']).resolve(strict=True):
        raise ValueError(f'Workspace binding changed: {name}')
    return {'name': name, 'cwd': str(cwd), 'head': git(cwd, 'rev-parse', 'HEAD').decode().strip(), 'branch': git(cwd, 'branch', '--show-current').decode().strip() or None, 'status': git(cwd, 'status', '--porcelain', '--untracked-files=all').decode(errors='replace'), 'report': member['report'], 'report_exists': Path(member['report']).is_file() and not Path(member['report']).is_symlink()}


def observe(args, collect: bool = False) -> dict:
    run, record = load(args.run_dir)
    output = {'version': 1, 'captured_at': stamp(), 'base': record['base'], 'manifest': str(run / 'workset.json'), 'members': [], 'errors': []}
    destination = None
    if collect:
        destination = run / 'collections' / uuid.uuid4().hex[:12]
        destination.mkdir(parents=True, exist_ok=False)
        output['collection'] = str(destination / 'collection.json')
    for member in record['members']:
        try:
            state = inspect_member(run, record, member)
            if collect:
                cwd = Path(state['cwd'])
                tree = snapshot(cwd, state['head'], destination)
                patch = git(cwd, 'diff', '--binary', '--no-ext-diff', '--no-textconv', record['base'], tree, '--')
                patch_path = destination / (member['name'] + '.patch')
                patch_path.write_bytes(patch)
                state.update({'tree': tree, 'patch': str(patch_path), 'patch_sha256': hashlib.sha256(patch).hexdigest(), 'changed_files': [os.fsdecode(p) for p in git(cwd, 'diff', '--name-only', '-z', record['base'], tree, '--').split(b'\0') if p]})
                # Reports are separate from source patches. Copy only a regular file at the assigned path.
                report = run / 'reports' / (member['name'] + '.md')
                if report.is_file() and not report.is_symlink():
                    saved_report = destination / (member['name'] + '.md')
                    saved_report.write_bytes(report.read_bytes())
                    state['saved_report'] = str(saved_report)
            output['members'].append(state)
        except (OSError, ValueError, subprocess.SubprocessError) as error:
            output['errors'].append({'member': member.get('name'), 'error': str(error)})
    if destination:
        write_json(destination / 'collection.json', output)
    return output


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest='command', required=True)
    create = sub.add_parser('prepare', help='Create separate branches/worktrees from one baseline; preserve source checkout')
    create.add_argument('--repo', type=Path, required=True)
    create.add_argument('--run-dir', type=Path, required=True)
    create.add_argument('--kind', choices=['swarm', 'arena'], required=True)
    create.add_argument('--members', nargs='+', required=True)
    create.add_argument('--base', default='HEAD')
    baseline = create.add_mutually_exclusive_group()
    baseline.add_argument('--snapshot', action='store_true', help='Include current working files using a private Git snapshot object; ignored files excluded')
    baseline.add_argument('--committed-only', action='store_true', help='Explicitly exclude local source changes')
    for name in ['status', 'collect']:
        command = sub.add_parser(name, help='Inspect workspaces' if name == 'status' else 'Capture complete patches and reports, including new non-ignored files')
        command.add_argument('--run-dir', type=Path, required=True)
    args = parser.parse_args()
    try:
        result = prepare(args) if args.command == 'prepare' else observe(args, args.command == 'collect')
        print(json.dumps(result, indent=2))
        return 2 if result.get('errors') else 0
    except (OSError, ValueError, KeyError, json.JSONDecodeError, subprocess.SubprocessError) as error:
        print(json.dumps({'error': str(error)}, indent=2), file=sys.stderr)
        return 2


if __name__ == '__main__':
    raise SystemExit(main())
