import {join,dirname,delimiter} from 'node:path';
import {fileURLToPath,pathToFileURL} from 'node:url';
import type {ExtensionAPI} from '@earendil-works/pi-coding-agent';
import {verifyDependency,verifyCli} from './subagents/dependency.mjs';
const root=dirname(dirname(fileURLToPath(import.meta.url)));
export default async function(pi:ExtensionAPI){
 let dir:string,cli:string;
 try{dir=verifyDependency(root);cli=verifyCli(root);}catch(error){
  pi.on('session_start',async(_event,ctx)=>ctx.ui.notify(error.message,'warning'));
  return;
 }
 const upstream=await import(pathToFileURL(join(dir,'index.ts')).href);
 await upstream.default(pi);
 // In children upstream installs its control bridge; only parents need CLI guidance.
 if(process.env.PI_SUBAGENT_RUN_DIR)return;
 const bin=dirname(cli);
 const prepend=()=>{const paths=(process.env.PATH||'').split(delimiter);if(!paths.includes(bin))process.env.PATH=[bin,...paths].join(delimiter);};
 prepend();
 pi.on('before_agent_start',async event=>{
  prepend();
  return {systemPrompt:event.systemPrompt+`\nSubagents use badlogic's native CLI at ${cli} and its discovered subagent skill. Read that skill when delegating. Pass --no-extensions on spawn so upstream explicitly loads its control bridge, including when the parent was launched with -e. Tool selection, working directories, and lifecycle use upstream flags directly. There is no SDLC role wrapper, scheduler, or execution budget.\n`};
 });
}
