#!/usr/bin/env node
// Explicit operator setup. Does not install packages globally or modify Pi settings.
import {spawnSync} from 'node:child_process';
import {existsSync,mkdirSync,mkdtempSync,renameSync,rmSync,writeFileSync,lstatSync,symlinkSync} from 'node:fs';
import {dirname,join} from 'node:path';
import {fileURLToPath} from 'node:url';
import {dependencyRecord,dependencyPath,verifyDependency,dependencyCliPath,verifyCli} from '../extensions/subagents/dependency.mjs';
const root=dirname(dirname(fileURLToPath(import.meta.url)));
const run=(command,args,options={})=>{
 const r=spawnSync(command,args,{encoding:'utf8',timeout:120000,stdio:['ignore','pipe','pipe'],...options});
 if(r.error||r.status!==0)throw new Error(r.error?.message||r.stderr.trim()||`${command} failed`);
 return r.stdout.trim();
};
try{
 const args=process.argv.slice(2);if(args.some(a=>a!=='--check'))throw new Error('Usage: setup-subagents.mjs [--check]');
 run('tmux',['-V']);
 if(args.includes('--check')||existsSync(dependencyPath(root))){
  verifyDependency(root);
  if(args.includes('--check'))verifyCli(root);
 }else{
  const record=dependencyRecord(root);
  mkdirSync(join(root,'.dependencies'),{recursive:true});
  const stage=mkdtempSync(join(root,'.dependencies','.setup-'));
  try{
   const checkout=join(stage,'pi-subagent');
   run('git',['clone','--no-checkout',record.repository,checkout]);
   run('git',['-C',checkout,'checkout','--detach',record.revision]);
   if(run('git',['-C',checkout,'rev-parse','HEAD'])!==record.revision)throw new Error('Unexpected dependency revision.');
   // Verify in a disposable package-shaped directory before installing.
   const probe=join(stage,'probe');mkdirSync(join(probe,'.dependencies'),{recursive:true});writeFileSync(join(probe,'dependencies.json'),JSON.stringify(record));
   renameSync(checkout,join(probe,'.dependencies/pi-subagent'));verifyDependency(probe);
   mkdirSync(join(root,'.dependencies'),{recursive:true});renameSync(join(probe,'.dependencies/pi-subagent'),dependencyPath(root));
   console.log('Persistent subagents fetched locally. Reload Pi; the SDLC package loads the extension.');
  }finally{rmSync(stage,{recursive:true,force:true});}
 }
 if(!args.includes('--check')){
  const cli=dependencyCliPath(root);mkdirSync(dirname(cli),{recursive:true});
  let present=false;try{lstatSync(cli);present=true;}catch{}
  if(!present)symlinkSync('../pi-subagent/subagent.ts',cli);
  verifyCli(root);
 }
 console.log('Reviewed badlogic source, native CLI link, and tmux are ready.');
}catch(error){console.error(error.message);process.exitCode=1;}
