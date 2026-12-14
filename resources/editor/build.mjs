import {build} from 'esbuild';
import {readFile,writeFile} from 'node:fs/promises';
import {fileURLToPath} from 'node:url';
import path from 'node:path';
const root=path.dirname(fileURLToPath(import.meta.url));
await build({entryPoints:[path.join(root,'index.js')],outfile:path.join(root,'../admin/tiptap.bundle.js'),bundle:true,minify:true,format:'iife',globalName:'MiluTiptap',target:'es2022',legalComments:'eof'});
const lock=JSON.parse(await readFile(path.join(root,'package-lock.json'),'utf8'));
let notices='Milu editor bundled dependencies. Rebuild: npm run build:editor\n';
for(const [name,info] of Object.entries(lock.packages).sort(([a],[b])=>a.localeCompare(b))){
 if(!name||info.dev)continue;
 notices+=`\n--- ${name.replace('node_modules/','')} ${info.version} (${info.license||'see package'}) ---\n`;
 for(const file of ['LICENSE','LICENSE.md','LICENSE.txt','license','license.md','license.txt']){
  try{notices+=await readFile(path.join(root,name,file),'utf8');notices+='\n';break}catch{}
 }
}
await writeFile(path.join(root,'../admin/tiptap.LICENSE.txt'),notices);
const output=path.join(root,'../admin/tiptap.bundle.js');
await writeFile(output,await readFile(output,'utf8')+'\n/*\n'+notices.replaceAll('*/','* /')+'\n*/\n');
