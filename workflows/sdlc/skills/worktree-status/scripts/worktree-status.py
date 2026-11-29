#!/usr/bin/env python3
"""Read Git worktree state and recorded manual-workflow checkpoints without changing them."""
from __future__ import annotations

import argparse
import json
import os
from pathlib import Path
import re
import subprocess
import sys


def git(repo: Path,*args: str) -> str:
    result=subprocess.run(['git','--no-optional-locks','-C',str(repo),*args],capture_output=True,timeout=20)
    if result.returncode:
        raise ValueError(result.stderr.decode(errors='replace').strip() or 'Git command failed')
    return result.stdout.decode('utf-8',errors='surrogateescape')


def worktrees(repo: Path) -> list[dict]:
    entries=[]
    for block in git(repo,'worktree','list','--porcelain','-z').split('\0\0'):
        if not block.strip('\0'):
            continue
        item={}
        for field in block.split('\0'):
            key,_,value=field.partition(' ')
            if key:item[key]=value or True
        if 'worktree' in item:entries.append(item)
    return entries


def dirty_state(path: Path) -> dict:
    tokens=iter(git(path,'status','--porcelain=v1','-z','--untracked-files=all').split('\0'))
    counts={'staged':0,'unstaged':0,'untracked':0,'conflicted':0}
    for entry in tokens:
        if not entry:
            continue
        state=entry[:2]
        if state=='??':
            counts['untracked']+=1
        elif state in {'DD','AU','UD','UA','DU','AA','UU'}:
            counts['conflicted']+=1
        else:
            if state[0]!=' ':counts['staged']+=1
            if state[1]!=' ':counts['unstaged']+=1
        if 'R' in state or 'C' in state:next(tokens,None)
    return {'dirty':any(counts.values()),**counts}


def known(value: str | None) -> bool:
    return bool(value and not value.startswith('[') and value.lower() not in {'none','unknown','not recorded'})


def checkpoints(worktree: Path,branch: str | None) -> tuple[list[dict],list[str]]:
    records=[];warnings=[]
    for path in sorted(worktree.glob('docs/tasks/*/progress.md')):
        record={'file':str(path.relative_to(worktree))}
        try:
            resolved=path.resolve(strict=True)
            if not resolved.is_relative_to(worktree.resolve()):
                raise ValueError('Checkpoint points outside this worktree; not read')
            if resolved.stat().st_size>262144:
                raise ValueError('Checkpoint exceeds 256 KiB; reduce it or inspect explicitly')
            text=resolved.read_text(encoding='utf-8')
            match=re.search(r'^## Current checkpoint\s*\n(.*?)(?=^## |\Z)',text,re.M|re.S)
            if not match:
                raise ValueError('Current checkpoint section not found')
            fields={}
            for line in match.group(1).splitlines():
                field=re.match(r'^\s*(?:-\s*)?([^:]+):\s*(.*?)\s*$',line)
                if field:
                    key,value=field.groups()
                    if key in fields:raise ValueError('Duplicate checkpoint field: '+key)
                    fields[key]=value
            record.update(recorded_worktree=fields.get('Worktree'),recorded_branch=fields.get('Branch / base'),
                          approved_design=fields.get('Approved design'),authorized_task=fields.get('Authorized task'),
                          stage_session=fields.get('Stage / active session'),next_action=fields.get('Next action'))
            recorded=record['recorded_worktree']
            record['binding']='unbound'
            if known(recorded):
                if not Path(recorded).is_absolute():
                    record['binding']='invalid';warnings.append(f"{record['file']}: recorded worktree is not absolute")
                elif Path(recorded).resolve()==worktree.resolve():
                    record['binding']='matches'
                    recorded_branch=record['recorded_branch']
                    if known(recorded_branch) and recorded_branch.split(' / ',1)[0]!=branch:
                        warnings.append(f"{record['file']}: recorded branch differs from current Git branch")
                else:
                    record['binding']='other-worktree'
        except (OSError,UnicodeError,ValueError,RuntimeError) as exc:
            record['error']=str(exc);warnings.append(f"{record['file']}: {exc}")
        records.append(record)
    matching=[record for record in records if record.get('binding')=='matches']
    if len(matching)>1:warnings.append('Multiple checkpoints match this worktree; current task is ambiguous')
    elif records and not matching:warnings.append('No checkpoint is bound to this worktree; do not infer the active task')
    return records,warnings


def snapshot(repo: Path) -> dict:
    # Establish the selected repository before inspecting its registered worktrees.
    common=git(repo,'rev-parse','--git-common-dir').strip()
    results=[];errors=[]
    for item in worktrees(repo):
        path=Path(item['worktree'])
        branch=item.get('branch')
        branch=branch.removeprefix('refs/heads/') if isinstance(branch,str) else None
        row={'worktree':str(path),'branch':branch,'head':item.get('HEAD'),
             'detached':'detached' in item,'bare':'bare' in item,
             'locked':item.get('locked',False),'prunable':item.get('prunable',False),
             'checkpoints':[],'warnings':[]}
        try:
            if row['bare']:
                row['status']='bare'
            else:
                if not path.is_dir():raise ValueError('Worktree directory is unavailable')
                actual_common=git(path,'rev-parse','--git-common-dir').strip()
                expected=(repo/common).resolve()
                actual=(path/actual_common).resolve()
                if expected!=actual:raise ValueError('Path now belongs to another repository; not inspected')
                row.update(status='available',files=dirty_state(path))
                row['checkpoints'],row['warnings']=checkpoints(path,branch)
                if any(record.get('error') for record in row['checkpoints']):errors.append(str(path))
        except (OSError,ValueError,subprocess.TimeoutExpired) as exc:
            row.update(status='unavailable',error=str(exc));errors.append(str(path))
        results.append(row)
    return {'status':'partial' if errors else 'complete','repository':str(repo.resolve()),
            'worktrees':results,'limitations':'Git state is observed; checkpoint fields are recorded claims, not validated approvals, session liveness, or permission to continue'}


def main() -> int:
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--repo',type=Path,default=Path.cwd(),help='Directory in the selected repository (default: current directory)')
    parser.add_argument('--json',action='store_true')
    args=parser.parse_args()
    try:
        result=snapshot(args.repo.resolve(strict=True))
    except (OSError,ValueError,subprocess.TimeoutExpired) as exc:
        result={'status':'error','error':str(exc)}
    if args.json:print(json.dumps(result,indent=2))
    elif result['status']=='error':print('Worktree status:',result['error'])
    else:
        for item in result['worktrees']:
            counts=item.get('files',{})
            changes=', '.join(f'{k}={v}' for k,v in counts.items() if k!='dirty' and v)
            print(f"{item['worktree']} | {item['branch'] or ('bare' if item['bare'] else 'detached')} | {item['status']} | {changes or 'clean' if item['status']=='available' else 'not inspected'}")
            for record in item['checkpoints']:
                print(f"  {record['file']} [{record.get('binding','unreadable')}]: recorded task={record.get('authorized_task') or 'unknown'}; approved={record.get('approved_design') or 'unknown'}; stage/session={record.get('stage_session') or 'unknown'}; next={record.get('next_action') or 'unknown'}")
            for warning in item['warnings']:print('  WARNING:',warning)
            if item.get('error'):print('  ERROR:',item['error'])
        print(result['limitations'])
    return 0 if result['status']=='complete' else 2


if __name__=='__main__':
    sys.exit(main())
