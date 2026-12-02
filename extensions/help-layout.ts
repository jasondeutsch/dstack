export interface HelpSection {
 title:string;
 rows:Array<{command:string;description:string;example:string}>;
}
const cell=(text:string)=>text.replaceAll('\\','\\\\').replaceAll('|','\\|').replace(/\r?\n/g,' ');
export function formatCommandHelp(sections:HelpSection[],notes:string[]=[],width=120):string {
 const blocks=['# SDLC'];
 for(const section of sections){
  blocks.push(`## ${section.title}`);
  if(width>=96){
   blocks.push('| Command | Description | Example |\n| :--- | :--- | :--- |\n'+section.rows.map(row=>`| \`${cell(row.command)}\` | ${cell(row.description)} | \`${cell(row.example)}\` |`).join('\n'));
  }else{
   blocks.push(section.rows.map(row=>`- \`${row.command}\`  \n  ${row.description}  \n  Example: \`${row.example}\``).join('\n\n'));
  }
 }
 if(notes.length)blocks.push('## Command conflicts\n\n'+notes.map(note=>'- '+note).join('\n'));
 return blocks.join('\n\n');
}
