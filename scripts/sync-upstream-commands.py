#!/usr/bin/env python3
"""Regenerate the runtime command catalog from reviewed vendored TOML. Python 3.11+; no network."""
import argparse
import hashlib
import json
from pathlib import Path
import tomllib

root = Path(__file__).resolve().parents[1]
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('--check', action='store_true')
args = parser.parse_args()
source = root / 'vendor/addy-agent-skills'
commands = {}
for path in sorted((source / 'commands').glob('*.toml')):
    data = tomllib.loads(path.read_text())
    if not all(isinstance(data.get(key), str) and data[key].strip() for key in ['description', 'prompt']):
        raise SystemExit('Missing description/prompt: ' + str(path))
    commands[path.stem] = {'description': data['description'], 'prompt': data['prompt'], 'source': 'commands/' + path.name, 'source_sha256': hashlib.sha256(path.read_bytes()).hexdigest()}
target = source / 'commands.json'
text = json.dumps(commands, indent=2) + '\n'
if args.check:
    if target.read_text() != text:
        raise SystemExit('Command catalog differs from reviewed TOML; regenerate and review it.')
    print('Upstream command prompts match the vendored TOML exactly.')
else:
    target.write_text(text)
    manifest = root / 'vendor/manifest.json'
    hashes = json.loads(manifest.read_text())
    hashes[str(target.relative_to(root / 'vendor'))] = hashlib.sha256(target.read_bytes()).hexdigest()
    manifest.write_text(json.dumps(hashes, indent=2) + '\n')
    print('Regenerated command catalog and checksum. Review upstream changes before accepting them.')
