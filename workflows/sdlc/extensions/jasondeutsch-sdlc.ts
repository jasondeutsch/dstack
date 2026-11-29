import {dirname,resolve} from 'node:path';
import {fileURLToPath} from 'node:url';
import type {ExtensionAPI,ExtensionCommandContext} from '@earendil-works/pi-coding-agent';
import {Text} from '@earendil-works/pi-tui';
import {verifyDependency} from './subagents/dependency.mjs';
import {readConfig,skillCatalog,filterSkills,personaCatalog} from './catalog.ts';

const root=resolve(dirname(fileURLToPath(import.meta.url)),'..');
export function catalog(){return skillCatalog(root);}
export default function(pi:ExtensionAPI){
 const config=readConfig(root),bindings=config.commands;
 pi.registerMessageRenderer('sdlc-report',(message,_options,theme)=>new Text(theme.fg('accent','sdlc')+'\n'+String(message.content),1,1));
 const report=(content:string)=>pi.sendMessage({customType:'sdlc-report',content,display:true},{triggerTurn:false});
 const skillFor=binding=>catalog().find(skill=>skill.id===binding.skill);
 const describe=binding=>{
  const skill=skillFor(binding);return `${binding.sourceLabel||skill?.label||'sdlc'}: ${skill?.description||'Missing configured skill: '+binding.skill}`;
 };
 const collisionNotes=()=>{
  const commands=pi.getCommands();
  return bindings.filter(b=>b.direct).flatMap(binding=>{
   const matching=commands.filter(c=>c.name===binding.name||c.name.startsWith(binding.name+':'));
   if(matching.length<2&&!matching.some(c=>c.name.startsWith(binding.name+':')))return [];
   const ours=matching.find(c=>c.source==='extension'&&c.sourceInfo.path===fileURLToPath(import.meta.url));
   return [`/${binding.name} conflicts with another resource (${matching.map(c=>`/${c.name}: ${c.sourceInfo.path}`).join('; ')}). Use ${ours?'/'+ours.name+' or ':''}/sdlc ${binding.name} for SDLC.`];
  });
 };
 const help=()=>{
  const rows=bindings.map(binding=>[`${binding.direct?'/':'/sdlc '}${binding.name} ${binding.argument||'<assignment>'}`,describe(binding)]);
  rows.push(['/sdlc skills [query]','sdlc: Search upstream names/descriptions; show source, loading status, and invocation.'],['/sdlc use <source:name> <assignment>','sdlc: Apply a selected method.'],['/sdlc agents','sdlc: Show badlogic readiness and optional upstream persona files.'],['/subagent','badlogic: Attach to an existing child session.'],['/sdlc help','sdlc: Show this guide.']);
  const notes=collisionNotes();
  return 'SDLC — engineering methods for Pi\n\n'+rows.map(([command,description])=>`${command}\n  ${description}`).join('\n')+(notes.length?'\n\nCommand conflicts:\n'+notes.join('\n'):'');
 };
 const dispatch=(id:string,assignment:string,ctx:ExtensionCommandContext)=>{
  const skill=catalog().find(s=>s.id===id);
  if(!skill){ctx.ui.notify('Unknown skill. Use /sdlc skills [query].','error');return;}
  if(skill.status==='deferred'){ctx.ui.notify(`${skill.id} is deferred.`,'warning');return;}
  if(!assignment.trim()){report(`${skill.id}\n${skill.description}\n\nSupply an assignment and relevant paths.`);return;}
  if(!ctx.isIdle()||ctx.hasPendingMessages()){ctx.ui.notify('Wait for the current run and queued messages to finish.','warning');return;}
  pi.sendUserMessage(`Read ${skill.file} and apply its method to the assignment below. Read referenced resources only as needed. The current assignment and project instructions govern scope and permissions; use available Pi capabilities for harness-specific operations. If a required capability is unavailable, report the limitation.\n\nAssignment:\n${assignment}`,{expandPromptTemplates:false});
 };
 for(const binding of bindings.filter(b=>b.direct))pi.registerCommand(binding.name,{
  description:describe(binding),
  handler:async(args,ctx)=>{
   if(!args.trim()||args.trim()==='--help'){report(`/${binding.name} ${binding.argument||'<assignment>'}\n${describe(binding)}`);return;}
   dispatch(binding.skill,args,ctx);
  },
 });
 pi.on('session_start',async(_event,ctx)=>{for(const note of collisionNotes())ctx.ui.notify(note,'warning');});
 pi.on('context',async event=>({messages:event.messages.filter((m:any)=>!(m.role==='custom'&&m.customType==='sdlc-report'))}));
 pi.on('before_agent_start',async event=>({systemPrompt:event.systemPrompt+`\nSDLC package: ${root}. Default engineering source: ${config.sources.find(s=>s.id===config.defaultSource)?.label||config.defaultSource}. Read relevant skills on demand. Engineering methods belong to their source skills; commands select methods, not workflow transitions. Subagent execution belongs to badlogic's native CLI and discovered subagent skill; no custom subagent tool or role registry is provided. Deferred methods: ${config.deferredSkills.join(', ')}.\n`}));
 pi.registerCommand('sdlc',{
  description:'sdlc: Engineering methods, searchable skill metadata, and subagent setup.',
  getArgumentCompletions:prefix=>{
   if(prefix.startsWith('use ')){
    const fragment=prefix.slice(4);if(/\s/.test(fragment))return null;
    const matches=catalog().filter(s=>s.id.startsWith(fragment)).map(s=>({value:'use '+s.id,label:`${s.id} [${s.status}] — ${s.description}`}));return matches.length?matches:null;
   }
   const choices=[...bindings.map(b=>({name:b.name,description:describe(b)})),{name:'help',description:'Show command help.'},{name:'skills',description:'Search skill names and descriptions.'},{name:'use',description:'Apply a source-qualified skill.'},{name:'agents',description:'Show backend readiness and upstream persona files.'}];
   const matches=choices.filter(c=>c.name.startsWith(prefix)).map(c=>({value:c.name,label:`${c.name} — ${c.description}`}));return matches.length?matches:null;
  },
  handler:async(args,ctx)=>{
   const [,command='help',rest='']=args.trim().match(/^(\S+)(?:\s+([\s\S]*))?$/)||[];
   if(command==='help'){report(help());return;}
   if(command==='skills'){
    const matches=filterSkills(catalog(),rest);
    report(matches.length?matches.map(skill=>`${skill.id} [${skill.status}]\n  ${skill.description}\n  ${skill.status==='deferred'?'Deferred; not callable.':`/sdlc use ${skill.id} <assignment>`}`).join('\n\n'):`No skills match ${JSON.stringify(rest)}.`);return;
   }
   if(command==='agents'){
    let status;try{verifyDependency(root);status='badlogic: source installed. Run npm run check:subagents to verify CLI setup and tmux.';}catch(error){status=error.message;}
    const personas=personaCatalog(root);
    report(status+'\n\nExecution: native subagent spawn/status/wait/send/stop; /subagent attaches.\nOptional upstream persona files (pass with --file; not registered roles):\n'+personas.map(p=>`${p.label}: ${p.name}\n  ${p.description}\n  ${p.file}`).join('\n'));return;
   }
   if(command==='use'){
    const [,id='',assignment='']=rest.match(/^(\S+)(?:\s+([\s\S]*))?$/)||[];
    dispatch(id,assignment,ctx);return;
   }
   const binding=bindings.find(b=>b.name===command);
   if(!binding){ctx.ui.notify('Unknown command. Use /sdlc help.','error');return;}
   dispatch(binding.skill,rest,ctx);
  },
 });
}
