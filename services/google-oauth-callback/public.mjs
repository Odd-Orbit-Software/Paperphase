import {readFileSync} from 'node:fs';
import {secureHeaders} from './relay.mjs';
const files=new Map([
  ['/',['index.html','text/html; charset=utf-8']],
  ['/privacy',['privacy.html','text/html; charset=utf-8']],
  ['/style.css',['style.css','text/css; charset=utf-8']],
].map(([path,[file,type]])=>[path,{body:readFileSync(new URL('./public/'+file,import.meta.url)),type}]));
const errorPage=readFileSync(new URL('./public/error.html',import.meta.url));
const headers={...secureHeaders,'Content-Security-Policy':"default-src 'none'; style-src 'self'; frame-ancestors 'none'; base-uri 'none'; form-action 'none'"};
export function publicPage(request) {
  const file=files.get(new URL(request.url).pathname);if(!file)return null;
  if(!['GET','HEAD'].includes(request.method))return new Response(null,{status:405,headers:{...headers,Allow:'GET, HEAD'}});
  return new Response(request.method==='HEAD'?null:file.body,{headers:{...headers,'Content-Type':file.type}});
}
export function callbackError(status=400) { return new Response(errorPage,{status,headers:{...headers,'Content-Type':'text/html; charset=utf-8'}}); }
