import {readFileSync,readdirSync,existsSync} from 'node:fs';
import {join,resolve,sep} from 'node:path';
import {parseFrontmatter} from '@earendil-works/pi-coding-agent';

export function readSources(root:string){return JSON.parse(readFileSync(join(root,'config/sources.json'),'utf8'));}
export function readPiConfig(root:string){return JSON.parse(readFileSync(join(root,'pi/config/sdlc.json'),'utf8'));}
export function skillCatalog(root:string){
 const catalog=readSources(root),deferred=new Set(readPiConfig(root).deferredSkills||[]);
 const skillPaths=JSON.parse(readFileSync(join(root,'package.json'),'utf8')).pi.skills.map(path=>resolve(root,path));
 return catalog.sources.filter(source=>!source.optional||existsSync(join(root,source.path))).flatMap(source=>readdirSync(join(root,source.path),{withFileTypes:true})
  .filter(entry=>entry.isDirectory()&&existsSync(join(root,source.path,entry.name,'SKILL.md')))
  .map(entry=>{
   const file=resolve(root,source.path,entry.name,'SKILL.md');
   const {frontmatter}=parseFrontmatter(readFileSync(file,'utf8'));
   if(typeof frontmatter.name!=='string'||typeof frontmatter.description!=='string')throw new Error(`Missing skill metadata: ${file}`);
   const id=`${source.id}:${frontmatter.name}`;
   const loaded=skillPaths.some(path=>file===path||file.startsWith(path+sep));
   const status=deferred.has(id)?'deferred':loaded?'loaded':'reference';
   return {id,name:frontmatter.name,description:frontmatter.description.replace(/\s+/g,' ').trim(),source:source.id,label:source.label,file,status};
  })).sort((a,b)=>a.id.localeCompare(b.id));
}
export function filterSkills(skills,query:string){
 const tokens=query.toLowerCase().trim().split(/\s+/).filter(Boolean);
 return skills.filter(skill=>tokens.every(token=>`${skill.id} ${skill.description}`.toLowerCase().includes(token)));
}
export function personaCatalog(root:string){
 return (readSources(root).personas||[]).flatMap(source=>readdirSync(join(root,source.path)).filter(name=>name.endsWith('.md')).map(name=>{
  const file=join(root,source.path,name),{frontmatter}=parseFrontmatter(readFileSync(file,'utf8'));
  return {name:frontmatter.name||name,label:source.label,description:frontmatter.description||'',file};
 }));
}

export function bindingTarget(root:string,binding){
 if(Boolean(binding.skill)===Boolean(binding.command))throw new Error('Configure exactly one skill or upstream command target: '+binding.name);
 if(binding.skill){const skill=skillCatalog(root).find(s=>s.id===binding.skill);return skill?{...skill,type:'skill'}:undefined;}
 const [sourceId,name]=binding.command.split(':');
 const source=readSources(root).sources.find(s=>s.id===sourceId);
 if(!source?.commands)return undefined;
 const commands=JSON.parse(readFileSync(join(root,source.commands),'utf8')),command=commands[name];
 if(!command)return undefined;
 const file=resolve(root,source.commands,'..',command.source);
 return {id:binding.command,type:'command',name,description:command.description,prompt:command.prompt,file,label:source.label,status:'loaded'};
}
