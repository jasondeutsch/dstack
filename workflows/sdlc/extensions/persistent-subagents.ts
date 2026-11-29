import {join,dirname,delimiter} from 'node:path';
import {fileURLToPath,pathToFileURL} from 'node:url';
import type {ExtensionAPI} from '@earendil-works/pi-coding-agent';
import {verifyDependency} from './subagents/dependency.mjs';
const root=dirname(dirname(fileURLToPath(import.meta.url)));
export default async function(pi:ExtensionAPI){
 // Managed children load upstream's bridge directly, never this package adapter.
 if(process.env.PI_SUBAGENT_RUN_DIR)return;
 let dir:string;
 try{dir=verifyDependency(root);}catch(error){
  pi.on('session_start',async(_event,ctx)=>ctx.ui.notify(String(error.message),'warning'));
  return;
 }
 const upstream=await import(pathToFileURL(join(dir,'index.ts')).href);
 await upstream.default(pi);
 const bin=join(root,'skills/pi-delegation/scripts');
 const prepend=()=>{const paths=(process.env.PATH||'').split(delimiter);if(!paths.includes(bin))process.env.PATH=[bin,...paths].join(delimiter);};
 prepend();
 pi.on('before_agent_start',async event=>{
  prepend();
  return {systemPrompt:event.systemPrompt+`\nPersistent subagents are available through badlogic's CLI and /subagent attachment UI. The session-local subagent executable is the SDLC role-aware wrapper at ${join(bin,'subagent')}; if PATH is reset, invoke it by absolute path. Read ${join(root,'skills/pi-delegation/SKILL.md')} for bounded versus persistent mode. For persistent spawn, --role selects an SDLC role (default scout, file-inspection only). The wrapper overrides upstream's unrestricted default tools and disables child extension/skill/prompt discovery while retaining its control bridge. It supplies role instructions and package paths. Worker requires a separate linked Git worktree. Wait returns a reply but leaves the child alive. Preserve required evidence before stop, which deletes the transcript and metadata. Our bounded tool's cost/turn/time limits do not apply to persistent sessions. Swarm/arena remain deferred.\n`};
 });
}
