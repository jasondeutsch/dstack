#!/usr/bin/env python3
"""Check local documentation targets, symlinks, and required skill metadata.
No external requests, executable imports, dependency installs, or writes.
"""
from __future__ import annotations

import argparse
import json
from pathlib import Path
import re
import subprocess
import sys
from urllib.parse import unquote, urlsplit


def files_in(root: Path) -> list[Path]:
    result = subprocess.run(['git','-C',str(root),'ls-files','--cached','--others','--exclude-standard','-z'],capture_output=True,timeout=30)
    if result.returncode:
        raise ValueError('Cannot enumerate repository files: '+result.stderr.decode(errors='replace').strip())
    files = []
    for raw in set(result.stdout.split(b'\0')):
        if not raw:
            continue
        path = root / raw.decode('utf-8',errors='surrogateescape')
        if any(part in {'.git','node_modules','.factory','.venv','__pycache__'} for part in path.relative_to(root).parts):
            continue
        if path.exists() or path.is_symlink():
            files.append(path)
    return sorted(files)


def outside_fences(text: str) -> str:
    output = []
    marker = None
    for line in text.splitlines():
        match = re.match(r'^\s{0,3}(`{3,}|~{3,})',line)
        if match:
            fence = match.group(1)
            if marker is None:
                marker = fence
            elif fence[0] == marker[0] and len(fence) >= len(marker):
                marker = None
            output.append('')
        else:
            output.append('' if marker else line)
    return '\n'.join(output)


def metadata(text: str) -> dict[str,str]:
    match = re.match(r'\A---\r?\n(.*?)\r?\n---(?:\r?\n|$)',text,re.S)
    if not match:
        raise ValueError('Missing or unterminated YAML frontmatter')
    fields = {}
    lines = match.group(1).splitlines()
    for index,line in enumerate(lines):
        item = re.match(r'^([a-zA-Z_][\w-]*):\s*(.*)$',line)
        if not item:
            continue
        key,value = item.groups()
        if key in fields:
            raise ValueError('Duplicate metadata key: '+key)
        if value in ('>','|','>-','|-','>+','|+'):
            continuation=[]
            for next_line in lines[index+1:]:
                if next_line and not next_line[0].isspace():
                    break
                continuation.append(next_line.strip())
            value=' '.join(continuation).strip()
        fields[key]=value.strip()
    return fields


def scalar(value: str) -> str:
    if value[:1] in ('"',"'"):
        if len(value)<2 or value[-1]!=value[0]:
            raise ValueError('Unterminated metadata string')
        return value[1:-1].strip()
    if not value or value in ('null','~','true','false') or value.startswith(('[','{')) or re.fullmatch(r'[+-]?\d+(?:\.\d+)?',value):
        raise ValueError('Expected a nonempty metadata string')
    return value


def run(root: Path) -> dict:
    errors=[]
    counts={'files':0,'documents':0,'links':0,'skills':0,'symlinks':0,'script_references':0}
    def error(path,message): errors.append({'path':str(path.relative_to(root)),'message':message})
    for path in files_in(root):
        counts['files']+=1
        if path.is_symlink():
            counts['symlinks']+=1
            try:
                if not path.exists(): error(path,'Broken symlink: '+str(path.readlink()))
            except OSError as exc: error(path,str(exc))
            continue  # Do not traverse bundles into canonical skills or external dependencies.
        if not path.is_file() or not (path.name.endswith(('.md','.md.template'))):
            continue
        try:
            text=path.read_text(encoding='utf-8')
        except (OSError,UnicodeError) as exc:
            error(path,str(exc));continue
        counts['documents']+=1
        visible=outside_fences(text)
        # Local inline/image links and reference definitions. Titles are not part of a path.
        targets=re.findall(r'!?\[[^\]\n]*\]\(\s*(<[^>\n]+>|[^\s)]+)(?:\s+["\'][^\n]*?["\'])?\s*\)',visible)
        targets+=re.findall(r'^\s{0,3}\[[^\]\n]+\]:\s*(<[^>\n]+>|\S+)',visible,re.M)
        for raw in targets:
            url=raw.strip('<>')
            parts=urlsplit(url)
            if parts.scheme or parts.netloc or not parts.path:
                continue
            counts['links']+=1
            target=(path.parent/unquote(parts.path)).resolve()
            if not target.exists(): error(path,'Missing local link target: '+url)
        if path.name!='SKILL.md':
            continue
        counts['skills']+=1
        try:
            fields=metadata(text)
            name=scalar(fields.get('name',''))
            desc=scalar(fields.get('description',''))
            if len(name)>64 or not re.fullmatch(r'[a-z0-9]+(?:-[a-z0-9]+)*',name):
                error(path,'Invalid skill name: '+name)
            if name!=path.parent.name: error(path,'Skill name must match its directory: '+name)
            if len(desc)>1024: error(path,'Description exceeds 1024 characters')
        except ValueError as exc: error(path,str(exc))
        # Bare skill-relative script mentions, including commands in code fences.
        # Ignore illustrative absolute paths such as /path/to/skill/scripts/helper.py.
        for rel in set(re.findall(r'(?<![\w/.-])(scripts/[\w./-]+\.(?:py|mjs|js|sh))\b',text)):
            counts['script_references']+=1
            if not (path.parent/rel).is_file():error(path,'Missing bundled script: '+rel)
    return {'status':'failed' if errors else 'passed','repo':str(root),'counts':counts,'errors':errors,
            'limits':'Local Markdown file targets only; no remote URLs, anchors, full YAML schema, code execution, or behavior validation'}


def main() -> int:
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--repo',type=Path,default=Path(__file__).resolve().parents[1])
    parser.add_argument('--json',action='store_true')
    args=parser.parse_args()
    try:
        root=args.repo.resolve(strict=True)
        top=subprocess.run(['git','-C',str(root),'rev-parse','--show-toplevel'],capture_output=True,text=True,timeout=30)
        if top.returncode or Path(top.stdout.strip()).resolve()!=root:
            raise ValueError('--repo must be a Git worktree root')
        result=run(root)
    except (OSError,ValueError,subprocess.TimeoutExpired) as exc:
        result={'status':'error','errors':[{'message':str(exc)}]}
    if args.json:print(json.dumps(result,indent=2))
    else:
        print('Repository checks:',result['status'])
        if result.get('counts'):print(', '.join(f'{k}={v}' for k,v in result['counts'].items()))
        for item in result['errors']:print(f"{item.get('path','repository')}: {item['message']}")
    return 2 if result['status']=='error' else 1 if result['errors'] else 0


if __name__=='__main__':
    sys.exit(main())
