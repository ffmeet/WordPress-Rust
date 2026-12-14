import {Editor} from '@tiptap/core';
import {MarkdownManager} from '@tiptap/markdown';
import {extensions,sourceContent,safeLink} from './extensions.js';
export function mount({textarea,onChange}){
 const doc=textarea.ownerDocument, label=textarea.closest('label'), toolbar=doc.createElement('div');toolbar.className='editor-toolbar';toolbar.setAttribute('role','group');toolbar.setAttribute('aria-label','编辑模式与格式');label.before(toolbar);
 const rich=doc.createElement('div');rich.className='visual-editor';label.after(rich);
 const note=doc.createElement('p');note.className='caption editor-mode-note';note.textContent='可视化与 Markdown 可随时切换；源码块在 Markdown 模式中编辑。';rich.after(note);
 const linkForm=doc.createElement('div');linkForm.className='editor-link-form';linkForm.hidden=true;
 const linkLabel=doc.createElement('label');linkLabel.className='field';linkLabel.textContent='链接地址';const linkInput=doc.createElement('input');linkInput.type='text';linkInput.placeholder='https://example.com';linkLabel.append(linkInput);
 const applyLink=doc.createElement('button');applyLink.type='button';applyLink.className='btn';applyLink.textContent='应用链接';const cancelLink=doc.createElement('button');cancelLink.type='button';cancelLink.className='btn';cancelLink.textContent='取消';linkForm.append(linkLabel,applyLink,cancelLink);toolbar.after(linkForm);
 let editor=null,mode='visual',syncing=false,baseline='',destroyed=false;
 const buttons=[];
 function emit(){syncing=true;try{onChange()}finally{syncing=false}}
 function sync(){if(!editor)return;baseline=editor.getMarkdown();textarea.value=baseline;emit();refresh()}
 function create(source){
  editor?.destroy();rich.replaceChildren();
  const schema=extensions();const manager=new MarkdownManager({extensions:schema});
  editor=new Editor({element:rich,extensions:schema,content:sourceContent({markdown:manager},source),editorProps:{attributes:{role:'textbox','aria-label':'可视化正文','aria-multiline':'true',spellcheck:'true'}},onUpdate:()=>sync(),onSelectionUpdate:()=>refresh()});
  baseline=source;
 }
 function button(text,run,active){const node=doc.createElement('button');node.type='button';node.className='btn btn-ghost';node.textContent=text;node.onmousedown=e=>e.preventDefault();node.onclick=()=>run();toolbar.append(node);buttons.push({node,active});return node}
 const visual=button('可视化',()=>setMode('visual'));const markdown=button('Markdown',()=>setMode('markdown'));
 const formats=[['标题',()=>editor.chain().focus().toggleHeading({level:2}).run(),()=>editor.isActive('heading',{level:2})],['加粗',()=>editor.chain().focus().toggleBold().run(),()=>editor.isActive('bold')],['斜体',()=>editor.chain().focus().toggleItalic().run(),()=>editor.isActive('italic')],['列表',()=>editor.chain().focus().toggleBulletList().run(),()=>editor.isActive('bulletList')],['编号',()=>editor.chain().focus().toggleOrderedList().run(),()=>editor.isActive('orderedList')],['引用',()=>editor.chain().focus().toggleBlockquote().run(),()=>editor.isActive('blockquote')],['代码块',()=>editor.chain().focus().toggleCodeBlock().run(),()=>editor.isActive('codeBlock')],['待办',()=>editor.chain().focus().toggleTaskList().run(),()=>editor.isActive('taskList')],['表格',()=>editor.chain().focus().insertTable({rows:3,cols:3,withHeaderRow:true}).run()]];
 for(const [text,run,active] of formats)button(text,run,active);
 button('链接',()=>{linkForm.hidden=false;linkInput.value=editor.getAttributes('link').href||'';linkInput.focus()});
 button('撤销',()=>editor.chain().focus().undo().run());button('重做',()=>editor.chain().focus().redo().run());
 const removeTable=button('删除表格',()=>editor.chain().focus().deleteTable().run());
 function refresh(){if(!editor)return;visual.setAttribute('aria-pressed',String(mode==='visual'));markdown.setAttribute('aria-pressed',String(mode==='markdown'));for(const {node,active} of buttons){if(node===visual||node===markdown)continue;node.disabled=mode!=='visual';if(active)node.setAttribute('aria-pressed',String(mode==='visual'&&active()))}removeTable.hidden=!editor.isActive('table')||mode!=='visual'}
 function setMode(next){
  if(next==='visual'&&(!editor||textarea.value!==baseline))create(textarea.value);
  mode=next;label.hidden=next==='visual';rich.hidden=next!=='visual';linkForm.hidden=true;refresh();
 }
 applyLink.onclick=()=>{const href=linkInput.value.trim();if(href&&!safeLink(href)){linkInput.setCustomValidity('请输入 http、https、邮箱或站内链接。');linkInput.reportValidity();return}linkInput.setCustomValidity('');if(href)editor.chain().focus().extendMarkRange('link').setLink({href}).run();else editor.chain().focus().extendMarkRange('link').unsetLink().run();linkForm.hidden=true};cancelLink.onclick=()=>{linkForm.hidden=true;editor.commands.focus()};linkInput.oninput=()=>linkInput.setCustomValidity('');
 function sourceInput(){if(syncing||destroyed)return;if(mode==='visual'){create(textarea.value);refresh()}}
 textarea.addEventListener('input',sourceInput);
 function invalid(){setMode('markdown')}
 textarea.addEventListener('invalid',invalid);
 create(textarea.value);setMode(mode);
 return {
  setMarkdown(value){textarea.value=value;create(value);setMode(mode)},
  insertMedia(item,url){if(mode==='visual'){if(item.mime.startsWith('image/'))editor.chain().focus().setImage({src:url,alt:item.alt||item.name}).run();else editor.chain().focus().insertContent({type:'paragraph',content:[{type:'text',text:item.name,marks:[{type:'link',attrs:{href:url}}]}]}).run()}else{const name=(item.alt||item.name).replace(/[\[\]\\\r\n]/gu,' ');textarea.setRangeText(`\n${item.mime.startsWith('image/')?'!':''}[${name}](${url})\n`,textarea.selectionStart,textarea.selectionEnd,'end');textarea.dispatchEvent(new Event('input',{bubbles:true}))}},
  destroy(){destroyed=true;editor?.destroy();textarea.removeEventListener('input',sourceInput);textarea.removeEventListener('invalid',invalid);toolbar.remove();rich.remove();note.remove();linkForm.remove();label.hidden=false},
 };
}
