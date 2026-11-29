#!/usr/bin/env node
// Role-aware entrypoint for the separately fetched badlogic CLI. No shell interpolation.
import {spawnSync} from 'node:child_process';
import {dirname,join} from 'node:path';
import {readFileSync} from 'node:fs';
import {fileURLToPath} from 'node:url';
import {verifyDependency} from '../../../extensions/subagents/dependency.mjs';
import {prepareJobs} from '../../../extensions/subagents/runner.mjs';
const root=join(dirname(fileURLToPath(import.meta.url)),'../../..');
try{
 const dir=verifyDependency(root),args=process.argv.slice(2);
 if(args[0]==='spawn'){
  let role='scout',cwd=process.cwd(),tools;const remaining=['spawn'];let assigned=false;
  const valueFlags=new Set(['--role','--cwd','--tools','--name','--provider','--model','--thinking','--prompt','--file']);
  for(let i=1;i<args.length;i++){
   const flag=args[i];
   if(valueFlags.has(flag)){
    const value=args[++i];if(!value||value.startsWith('--'))throw new Error(flag+' requires a value.');
    if(flag==='--role'){role=value;continue;}
    if(flag==='--cwd'){cwd=value;continue;}
    if(flag==='--tools'){tools=value.split(',').map(v=>v.trim()).filter(Boolean);continue;}
    if(flag==='--prompt'||flag==='--file')assigned=true;
    remaining.push(flag,value);
   }else remaining.push(flag);
  }
  if(!assigned)throw new Error('spawn requires an assignment through --prompt or --file.');
  const {jobs:[job]}=prepareJobs(root,[{agent:role,task:'Explicit persistent assignment',cwd}],process.cwd());
  const allowed=job.write?['read','grep','find','ls','bash','edit','write']:['read','grep','find','ls'];
  if(tools&&(!tools.length||tools.some(t=>!allowed.includes(t))))throw new Error('Requested tools exceed this role. Use --role worker in a separate linked worktree for writable tools.');
  const policy=`SDLC role instructions:\n${job.prompt}\n\nSDLC persistent delegation: work only on the supplied assignment in ${job.cwd}. No nested delegation or unassigned commits, pushes, merges, installs, or workspace changes. ${job.write?'Implement the assigned scope and report actual verification.':'Inspect files only; do not claim to have executed checks or repaired code.'} Relevant packaged skills may be read directly under ${join(root,'vendor/addy-agent-skills/skills')} and ${join(root,'skills')}. Swarm/arena are deferred.\n`;
  args.splice(0,args.length,...remaining,'--cwd',job.cwd,'--tools',(tools||allowed).join(','),'--no-extensions','--no-skills','--no-prompt-templates','--prompt',policy);
 }
 const result=spawnSync(process.execPath,[join(dir,'subagent.ts'),...args],{stdio:'inherit',env:process.env});
 if(result.error)throw result.error;
 process.exitCode=result.status??1;
}catch(error){console.error(error.message);process.exitCode=1;}
