import {readFileSync,readdirSync,existsSync} from 'node:fs';
import {join,resolve} from 'node:path';
import {parseFrontmatter} from '@earendil-works/pi-coding-agent';

export function readConfig(root:string){return JSON.parse(readFileSync(join(root,'config.json'),'utf8'));}
export function skillCatalog(root:string){
 const config=readConfig(root),deferred=new Set(config.deferredSkills||[]);
 return config.sources.filter(source=>!source.optional||existsSync(join(root,source.path))).flatMap(source=>readdirSync(join(root,source.path),{withFileTypes:true})
  .filter(entry=>entry.isDirectory()&&existsSync(join(root,source.path,entry.name,'SKILL.md')))
  .map(entry=>{
   const file=resolve(root,source.path,entry.name,'SKILL.md');
   const {frontmatter}=parseFrontmatter(readFileSync(file,'utf8'));
   if(typeof frontmatter.name!=='string'||typeof frontmatter.description!=='string')throw new Error(`Missing skill metadata: ${file}`);
   const id=`${source.id}:${frontmatter.name}`;
   return {id,name:frontmatter.name,description:frontmatter.description.replace(/\s+/g,' ').trim(),source:source.id,label:source.label,file,status:deferred.has(id)?'deferred':source.kind};
  })).sort((a,b)=>a.id.localeCompare(b.id));
}
export function filterSkills(skills,query:string){
 const tokens=query.toLowerCase().trim().split(/\s+/).filter(Boolean);
 return skills.filter(skill=>tokens.every(token=>`${skill.id} ${skill.description}`.toLowerCase().includes(token)));
}
export function personaCatalog(root:string){
 return (readConfig(root).personas||[]).flatMap(source=>readdirSync(join(root,source.path)).filter(name=>name.endsWith('.md')).map(name=>{
  const file=join(root,source.path,name),{frontmatter}=parseFrontmatter(readFileSync(file,'utf8'));
  return {name:frontmatter.name||name,label:source.label,description:frontmatter.description||'',file};
 }));
}
