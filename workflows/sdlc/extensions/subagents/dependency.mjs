import {readFileSync,lstatSync,realpathSync} from 'node:fs';
import {join} from 'node:path';
import {createHash} from 'node:crypto';
export function dependencyRecord(root){return JSON.parse(readFileSync(join(root,'dependencies.json'),'utf8'));}
export function dependencyPath(root){return join(root,'.dependencies','pi-subagent');}
export function verifyDependency(root){
 const record=dependencyRecord(root),dir=dependencyPath(root);
 for(const [name,hash]of Object.entries(record.files)){
  const file=join(dir,name);
  let bytes;try{if(!lstatSync(file).isFile())throw new Error();bytes=readFileSync(file);}catch{throw new Error('Persistent subagents are not set up. Run npm run setup:subagents in the SDLC package directory.');}
  if(createHash('sha256').update(bytes).digest('hex')!==hash)throw new Error('Persistent subagent source differs from the reviewed dependency: '+name+'. Inspect it before reinstalling.');
 }
 return dir;
}

export function dependencyCliPath(root){return join(root,'.dependencies','bin','subagent');}
export function verifyCli(root){
 const dir=verifyDependency(root),cli=dependencyCliPath(root);
 try{if(!lstatSync(cli).isSymbolicLink()||realpathSync(cli)!==realpathSync(join(dir,'subagent.ts')))throw new Error();}
 catch{throw new Error('Subagent CLI is not set up. Run npm run setup:subagents in the SDLC package directory.');}
 return cli;
}
