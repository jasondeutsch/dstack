#!/usr/bin/env node
// Package integrity/discovery checks only; no network, installs, or model calls.
import {readFileSync,readdirSync,lstatSync} from 'node:fs';
import {dirname,join,resolve,relative} from 'node:path';
import {fileURLToPath} from 'node:url';
import {createHash} from 'node:crypto';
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
const catalog=JSON.parse(readFileSync(join(root,'config/sources.json'),'utf8'));
const config=JSON.parse(readFileSync(join(root,'pi/config/sdlc.json'),'utf8'));
const pkg=JSON.parse(readFileSync(join(root,'package.json'),'utf8'));
const marketplace=JSON.parse(readFileSync(join(root,'.claude-plugin/marketplace.json'),'utf8'));
const claude=JSON.parse(readFileSync(join(root,'.claude-plugin/plugin.json'),'utf8'));
if(marketplace.name!=='dstack'||claude.name!=='dstack'||!marketplace.plugins.some(entry=>entry.name===claude.name&&entry.source==='./')){
 fail('Claude marketplace must install dstack from the repository root.');
}
for(const entry of ['.claude-plugin/marketplace.json','.claude-plugin/plugin.json','claude/install.sh','claude/launch.ts','claude/operator.ts','claude/mlflow.ts','operator/controller.ts',...claude.skills,...claude.agents,claude.commands,claude.hooks]){
 const path=resolve(root,entry);
 const rel=relative(root,path);
 if(!path.startsWith(root+'/')||!all.some(file=>file===path||file.startsWith(path+'/')))fail('Missing or escaping Claude component: '+entry);
 if(!pkg.files.some(dir=>rel===dir||rel.startsWith(dir+'/')))fail('Claude component absent from package files: '+entry);
}
for(const prompt of pkg.pi.prompts){
 const path=prompt.replace(/^\.\//,'');
 if(!all.includes(join(root,path)))fail('Missing Pi prompt: '+prompt);
 if(!pkg.files.some(entry=>path===entry||path.startsWith(entry+'/')))fail('Pi prompt absent from package files: '+prompt);
}
let count=0;const names=new Set();
for(const base of pkg.pi.skills.map(path=>path.replace(/^\.\//,'')))for(const p of all.filter(p=>(p===join(root,base)||p.startsWith(join(root,base)+'/'))&&p.endsWith('/SKILL.md'))) {
  const text=readFileSync(p,'utf8'),name=dirname(p).split('/').pop();
  const found=text.match(/^name:\s*([^\n]+)$/m)?.[1]?.trim();
  if(found!==name)fail('Skill name mismatch: '+p);
  if(names.has(found))fail('Duplicate active skill: '+found);
  names.add(found);count++;
  if(!/^description:\s*\S/m.test(text))fail('Missing description: '+p);
}
const ids=new Set();
for(const source of catalog.sources){
 if(ids.has(source.id))fail('Duplicate source: '+source.id);ids.add(source.id);
 const path=resolve(root,source.path);
 if(!path.startsWith(root+'/'))fail('Source escapes package: '+source.path);
}
if(catalog.defaultGuide){
 const [source,name]=catalog.defaultGuide.split(':');
 const entry=catalog.sources.find(s=>s.id===source);
 if(!entry||!all.includes(join(root,entry.path,name,'SKILL.md')))fail('Missing default lifecycle guide: '+catalog.defaultGuide);
}
for(const binding of config.commands){
 if(Boolean(binding.skill)===Boolean(binding.command)){fail('Configure exactly one target: '+binding.name);continue;}
 const [source,name]=(binding.command||binding.skill).split(':');
 const entry=catalog.sources.find(s=>s.id===source);
 if(binding.skill){
  if(!entry||!all.includes(join(root,entry.path,name,'SKILL.md')))fail('Missing command target: '+binding.skill);
 }else{
  if(!entry?.commands){fail('Missing upstream command catalog: '+source);continue;}
  const commands=JSON.parse(readFileSync(join(root,entry.commands),'utf8'));
  const command=commands[name];
  if(!command||typeof command.prompt!=='string'||!command.prompt.trim()||typeof command.description!=='string')fail('Missing upstream prompt: '+binding.command);
  else if(!all.includes(resolve(root,entry.commands,'..',command.source)))fail('Missing original command source: '+binding.command);
  else if(command.source_sha256!==createHash('sha256').update(readFileSync(resolve(root,entry.commands,'..',command.source))).digest('hex'))fail('Regenerate command catalog after source changes: '+binding.command);
 }
}
if(errors.length){console.error(errors.join('\n'));process.exitCode=1;}
else console.error(`Package integrity passed: ${count} discoverable skills, ${Object.keys(manifest).length} vendored files. No external symlinks.`);
