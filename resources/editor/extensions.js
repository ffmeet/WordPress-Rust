import {Node, mergeAttributes} from '@tiptap/core';
import StarterKit from '@tiptap/starter-kit';
import {Markdown} from '@tiptap/markdown';
import Image from '@tiptap/extension-image';
import {TableKit} from '@tiptap/extension-table';
import TaskList from '@tiptap/extension-task-list';
import TaskItem from '@tiptap/extension-task-item';

export function safeLink(value){
 if(!value||/[\s\x00-\x1f\x7f\\]/u.test(value))return false;
 if(value.startsWith('#')||(value.startsWith('/')&&!value.startsWith('//')))return true;
 try{return ['https:','http:','mailto:'].includes(new URL(value).protocol)}catch{return false}
}
export function localImage(value){
 try{return value?.startsWith('/storage/')&&!/[\\\x00-\x20\x7f]/u.test(value)&&new URL(value,'https://milu.invalid').pathname.startsWith('/storage/')}catch{return false}
}
const RawBlock=Node.create({
 name:'sourceBlock',group:'block',atom:true,selectable:true,
 addAttributes:()=>({raw:{default:''}}),
 parseHTML:()=>[{tag:'pre[data-milu-source]',getAttrs:element=>({raw:element.textContent})}],
 renderHTML:({node})=>['pre',{'data-milu-source':'true',class:'source-block'},node.attrs.raw],
 markdownTokenName:'html',
 parseMarkdown:token=>({type:'sourceBlock',attrs:{raw:token.raw||token.text||''}}),
 renderMarkdown:node=>node.attrs.raw,
});
const RawInline=Node.create({
 name:'sourceInline',group:'inline',inline:true,atom:true,
 addAttributes:()=>({raw:{default:''}}),
 parseHTML:()=>[{tag:'span[data-milu-source]',getAttrs:element=>({raw:element.textContent})}],
 renderHTML:({node})=>['span',{'data-milu-source':'true',class:'source-inline'},node.attrs.raw],
 markdownTokenizer:{name:'sourceInline',level:'inline',start:source=>source.indexOf('<'),tokenize:source=>{
  const match=/^(?:<!--[\s\S]*?-->|<\/?[A-Za-z][A-Za-z0-9-]*(?:\s[^<>]*?)?\s*\/?>)/u.exec(source);
  return match?{type:'sourceInline',raw:match[0]}:undefined;
 }},
 parseMarkdown:token=>({type:'sourceInline',attrs:{raw:token.raw}}),
 renderMarkdown:node=>node.attrs.raw,
});
const SafeImage=Image.extend({
 renderHTML({node,HTMLAttributes}){
  return localImage(node.attrs.src)?['img',mergeAttributes(HTMLAttributes,{loading:'lazy'})]:['span',{'data-external-image':'true',class:'external-image'},`图片：${node.attrs.alt||node.attrs.src||''}`];
 },
});
export function extensions(){return [
 StarterKit.configure({underline:false,trailingNode:false,link:{openOnClick:false,autolink:false,linkOnPaste:false,isAllowedUri:safeLink,HTMLAttributes:{rel:'noopener noreferrer',target:'_blank'}}}),
 RawBlock,RawInline,SafeImage,TableKit,TaskList,TaskItem.configure({nested:true}),Markdown.configure({markedOptions:{gfm:true}}),
]}
export function sourceContent(editor,source){
 // Keep dialects without a matching node intact rather than discarding their syntax.
 if(/^\[\^[^\]]+\]:|^:::[\w-]|^\$\$\s*$|^---\n[\s\S]*?\n---(?:\n|$)/mu.test(source))return {type:'doc',content:[{type:'sourceBlock',attrs:{raw:source}}]};
 return editor.markdown.parse(source);
}
