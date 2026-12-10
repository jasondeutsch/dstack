import {readFileSync} from 'node:fs';
import {dirname,resolve} from 'node:path';
import {fileURLToPath} from 'node:url';
import {getMarkdownTheme,type ExtensionAPI,type ExtensionCommandContext} from '@earendil-works/pi-coding-agent';
import {Text,Markdown} from '@earendil-works/pi-tui';
import {formatCommandHelp,type HelpSection} from './help-layout.ts';
import {readPiConfig,readSources,skillCatalog,filterSkills,personaCatalog,bindingTarget} from './catalog.ts';
import {registerOperator} from './operator.ts';

const root=resolve(dirname(fileURLToPath(import.meta.url)),'../..');
export function catalog(){return skillCatalog(root);}
export default function(pi:ExtensionAPI){
 const config=readPiConfig(root),bindings=config.commands;
 const sources=readSources(root);
 const compatibilityPath=resolve(root,'pi/compatibility.md');
 const compatibility=readFileSync(compatibilityPath,'utf8');
 pi.registerMessageRenderer('sdlc-report',(message,options,theme)=>{
  const details=message.details as {format?:string;sections?:HelpSection[];notes?:string[]}|undefined;
  const content=String(message.content),padding=options.outputPad??1;
  if(details?.format==='command-help')return new Markdown(content,padding,1,getMarkdownTheme(),undefined,{
   transform:(_markdown,width)=>formatCommandHelp(details.sections||[],details.notes||[],width),
  });
  return new Text(theme.fg('accent','sdlc')+'\n'+content,padding,1);
 });
 const report=(content:string,details:object={})=>pi.sendMessage({customType:'sdlc-report',content,display:true,details},{triggerTurn:false});
 const operatorBinding=bindings.find(binding=>binding.name==='operator');
 const startOperator=operatorBinding && registerOperator(pi,bindingTarget(root,operatorBinding).file,stage=>{
  const target=bindingTarget(root,bindings.find(binding=>binding.name===stage));
  if(!target?.file)throw new Error(`Missing dstack stage binding: ${stage}`);
  return target.file;
 },report);
 const describe=binding=>{
  if(binding.name==='operator'&&startOperator)return 'dstack [controller]: Assess an assignment and dispatch one SDLC stage in Pi.';
  const target=bindingTarget(root,binding);return `${target?.label||'sdlc'} [${target?.type||'missing'}]: ${target?.description||'Missing configured target: '+(binding.command||binding.skill)}`;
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
 const showHelp=()=>{
  const groups=new Map<string,HelpSection>();
  for(const binding of bindings){
   const target=bindingTarget(root,binding),label=target?.label||'sdlc';
   if(!groups.has(label))groups.set(label,{title:label,rows:[]});
   groups.get(label)!.rows.push({command:`${binding.direct?'/':'/sdlc '}${binding.name} ${binding.argument||'<assignment>'}`,description:describe(binding),example:`${binding.direct?'/':'/sdlc '}${binding.name} ${binding.example}`});
  }
  const sections=[...groups.values(),{title:'Toolkit',rows:[
   {command:'/sdlc skills [query]',description:'sdlc: Search skill names and descriptions.',example:'/sdlc skills architecture'},
   {command:'/sdlc agents',description:'sdlc: Show delegation availability and upstream persona files.',example:'/sdlc agents'},
   {command:'/subagents-fleet',description:'pi-subagents: Inspect, steer, or stop child runs.',example:'/subagents-fleet'},
   {command:'/sdlc help',description:'sdlc: Show this guide.',example:'/sdlc help'},
  ]}];
  const notes=collisionNotes();
  report(formatCommandHelp(sections,notes),{format:'command-help',sections,notes});
 };
 const dispatchTarget=(target,assignment:string,ctx:ExtensionCommandContext)=>{
  if(!target){ctx.ui.notify('Unknown command target. Use /sdlc help or /sdlc skills.','error');return;}
  if(target.status==='deferred'){ctx.ui.notify(`${target.id} is deferred.`,'warning');return;}
  if(!assignment.trim()&&target.type!=='command'){report(`${target.id} [${target.type||'skill'}]\n${target.description}\n\nSupply an assignment and relevant paths.`);return;}
  if(!ctx.isIdle()||ctx.hasPendingMessages()){ctx.ui.notify('Wait for the current run and queued messages to finish.','warning');return;}
  const compatibility=`Read ${compatibilityPath} for Pi execution mapping. Resolve named skills/personas through ${resolve(root,'config/sources.json')}; read the supporting method bodies, not just their descriptions.`;
  const content=target.type==='command'
   ? `Upstream command: ${target.file}\n${compatibility}\n\n${target.prompt.replaceAll('$ARGUMENTS',()=>assignment)}\n\nCommand arguments:\n${assignment}`
   : `Read ${target.file} and apply its method. ${compatibility}\n\nAssignment:\n${assignment}`;
  pi.sendUserMessage(content,{expandPromptTemplates:false});
 };
 for(const binding of bindings.filter(b=>b.direct))pi.registerCommand(binding.name,{
  description:describe(binding),
  handler:async(args,ctx)=>{
   if(!args.trim()||args.trim()==='--help'){report(`/${binding.name} ${binding.argument||'<assignment>'}\n${describe(binding)}`);return;}
   if(binding.name==='operator'&&startOperator)startOperator(args,ctx);
   else dispatchTarget(bindingTarget(root,binding),args,ctx);
  },
 });
 pi.on('session_start',async(_event,ctx)=>{for(const note of collisionNotes())ctx.ui.notify(note,'warning');});
 pi.on('context',async event=>({messages:event.messages.filter((m:any)=>!(m.role==='custom'&&m.customType==='sdlc-report'))}));
 pi.on('before_agent_start',async event=>({systemPrompt:event.systemPrompt+`\nSDLC package: ${root}. Default engineering source: ${sources.sources.find(s=>s.id===sources.defaultSource)?.label||sources.defaultSource}. Read relevant skills on demand. Dstack bindings compose upstream methods and select supporting analysis internally within the human assignment. Engineering methods belong to upstream command prompts and skills. Apply full command compositions. Direct method commands execute the assigned method. Subagent execution belongs to the separately installed pi-subagents package. Read its installed guide and actual tool schemas. Delegation is optional unless required by the assignment. Deferred methods: ${config.deferredSkills.join(', ')}.\n${compatibility}\n`}));
 pi.registerCommand('sdlc',{
  description:'sdlc: Engineering methods, searchable skill metadata, and subagent setup.',
  getArgumentCompletions:prefix=>{
   const choices=[...bindings.map(b=>({name:b.name,description:describe(b)})),{name:'help',description:'Show command help.'},{name:'skills',description:'Search skill names and descriptions.'},{name:'agents',description:'Show backend readiness and upstream persona files.'}];
   const matches=choices.filter(c=>c.name.startsWith(prefix)).map(c=>({value:c.name,label:`${c.name} — ${c.description}`}));return matches.length?matches:null;
  },
  handler:async(args,ctx)=>{
   const [,command='help',rest='']=args.trim().match(/^(\S+)(?:\s+([\s\S]*))?$/)||[];
   if(command==='help'){showHelp();return;}
   if(command==='skills'){
    const matches=filterSkills(catalog(),rest);
    report(matches.length?matches.map(skill=>`${skill.id} [${skill.status}]\n  ${skill.description}\n  ${skill.status==='deferred'?'Deferred.':skill.status==='reference'?'Reference only; not loaded as a Pi skill.':`/skill:${skill.name}`}`).join('\n\n'):`No skills match ${JSON.stringify(rest)}.`);return;
   }
   if(command==='agents'){
    const names=new Set(pi.getAllTools().map(tool=>tool.name));
    const present=names.has('subagent')||names.has('subagents_enable');
    const status=present?'pi-subagents interface registered. Registration is not a launch or authentication check; use /subagents-doctor and the installed guide.':`Delegation interface unavailable. Install ${config.delegation.source}, start a fresh Pi session, and use /subagents-doctor.`;
    const personas=personaCatalog(root);
    report(status+'\n\nBackend: '+config.delegation.source+'\nUse /subagents-guide for installed-version help and /subagents-fleet for run control.\nOptional upstream persona references (not registered pi-subagents agents):\n'+personas.map(p=>`${p.label}: ${p.name}\n  ${p.description}\n  ${p.file}`).join('\n'));return;
   }
   const binding=bindings.find(b=>b.name===command);
   if(!binding){ctx.ui.notify('Unknown command. Use /sdlc help.','error');return;}
   const target=bindingTarget(root,binding);
   if(rest.trim()==='--help'){
    if(binding.name==='operator'&&startOperator)report(`/sdlc operator ${binding.argument||'<assignment>'}\n${describe(binding)}`);
    else report(`${target?.id||command} [${target?.type||'missing'}]\n${describe(binding)}\nSource: ${target?.file||'unavailable'}`);
    return;
   }
   if(binding.name==='operator'&&startOperator&&rest.trim())startOperator(rest,ctx);
   else dispatchTarget(target,rest,ctx);
  },
 });
}
