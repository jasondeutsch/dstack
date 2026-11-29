#!/usr/bin/env node
// Package integrity/discovery checks only; no network, installs, or model calls.
import {readFileSync,readdirSync,lstatSync,realpathSync} from 'node:fs';
import {dirname,join,resolve,relative} from 'node:path';
import {fileURLToPath} from 'node:url';
import {createHash} from 'node:crypto';
import {loadConfig} from '../extensions/subagents/runner.mjs';
const root=resolve(dirname(fileURLToPath(import.meta.url)),'..');
const errors=[];
const fail=message=>errors.push(message);
function files(dir) {
  return readdirSync(dir).flatMap(name=>{
    if(name==='.dependencies'||name==='node_modules'||name.endsWith('.tgz')||name==='.git')return [];
    const p=join(dir,name),s=lstatSync(p);
    if(s.isSymbolicLink()){fail(`Symlink is not portable: ${relative(root,p)}`);return [];}
    return s.isDirectory()?files(p):[p];
  });
}
const all=files(root);
const manifest=JSON.parse(readFileSync(join(root,'vendor/manifest.json'),'utf8'));
for(const [rel,hash] of Object.entries(manifest)) {
  const p=resolve(root,'vendor',rel);
  if(!p.startsWith(join(root,'vendor')+'/')){fail('Escaping vendor manifest path: '+rel);continue;}
  try{if(createHash('sha256').update(readFileSync(p)).digest('hex')!==hash)fail('Vendor changed: '+rel);}catch{fail('Vendor missing: '+rel);}
}
for(const p of all.filter(p=>p.startsWith(join(root,'vendor')+'/')&&!p.endsWith('/manifest.json')))if(!Object.hasOwn(manifest,relative(join(root,'vendor'),p)))fail('Unrecorded vendor file: '+p);
let count=0;const names=new Set();
for(const base of ['vendor/addy-agent-skills/skills','skills'])for(const name of readdirSync(join(root,base))) {
  const p=join(root,base,name,'SKILL.md');let text;
  try{text=readFileSync(p,'utf8');}catch{fail('Missing SKILL.md: '+p);continue;}
  const found=text.match(/^name:\s*([^\n]+)$/m)?.[1]?.trim();
  if(found!==name)fail('Skill name mismatch: '+p);
  if(names.has(found))fail('Duplicate active skill: '+found);
  names.add(found);count++;
  if(!/^description:\s*\S/m.test(text))fail('Missing description: '+p);
}
const roles=JSON.parse(readFileSync(join(root,'agents/roles.json'),'utf8'));
for(const [name,role] of Object.entries(roles)) {
  try{const p=realpathSync(resolve(root,'agents',role.prompt));if(!p.startsWith(root+'/'))fail('Escaping role: '+name);}catch{fail('Missing role: '+name);}
}
try{loadConfig(root);}catch(e){fail(String(e));}
if(errors.length){console.error(errors.join('\n'));process.exitCode=1;}
else console.error(`Package integrity passed: ${count} discoverable skills, ${Object.keys(roles).length} roles, ${Object.keys(manifest).length} vendored files. No external symlinks.`);
