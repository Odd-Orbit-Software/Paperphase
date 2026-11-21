import {test} from 'node:test';
import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {createBroker,scopes,publicOrigin} from './broker.mjs';
const client={client_id:'fixture.apps.googleusercontent.com',client_secret:'fixture-client-secret',redirect_uris:[publicOrigin+'/oauth/google/callback']};
const signingKey=Buffer.alloc(32,17),verifier='v'.repeat(43),challenge=createHash('sha256').update(verifier).digest('base64url');
const jsonRequest=(path,body,capability)=>new Request(publicOrigin+path,{method:'POST',headers:{'content-type':'application/json',...(capability?{authorization:'Bearer '+capability}:{})},body:JSON.stringify(body)});
const token=(refresh='fixture-refresh')=>({access_token:'fixture-access',refresh_token:refresh,expires_in:3600,token_type:'Bearer',scope:scopes.join(' ')});
const begin=async(handle,return_to='http://kitchen.local:8080/api/google/callback')=>{const response=await handle(jsonRequest('/oauth/google/begin',{return_to,code_challenge:challenge}));assert.equal(response.status,200);return response.json();};
const callback=async(handle,session,code='fixture-code')=>handle(new Request(publicOrigin+'/oauth/google/callback?'+new URLSearchParams({state:session.state,code})));
const exchange=(handle,session,result,code_verifier=verifier,capability=session.capability)=>handle(jsonRequest('/oauth/google/exchange',{state:session.state,result,code_verifier},capability));

test('ticket exchange binds separate Pis, capability and PKCE; browser carries no code or token',async()=>{
 const calls=[];const handle=createBroker({client,signingKey,fetcher:async(url,options)=>{calls.push({url,options});return Response.json(token());}});
 const first=await begin(handle),second=await begin(handle,'http://other-pi:8080/api/google/callback');
 assert.notEqual(first.state,second.state);assert.ok(!first.url.includes(client.client_secret)&&!first.url.includes(verifier));
 const response=await callback(handle,first);assert.equal(response.status,303);const target=new URL(response.headers.get('location'));assert.equal(target.origin,'http://kitchen.local:8080');assert.equal(target.searchParams.get('code'),null);assert.ok(!target.href.includes('fixture-code'));const result=target.searchParams.get('broker_result');
 assert.equal((await exchange(handle,first,result,verifier,second.capability)).status,401);
 assert.equal((await exchange(handle,first,result,'x'.repeat(43))).status,401);
 const accepted=await exchange(handle,first,result);assert.equal(accepted.status,200);const value=await accepted.json();assert.equal(value.refresh_token,'fixture-refresh');assert.ok(value.refresh_proof.startsWith('prf1.'));
 assert.equal(calls.length,1);assert.equal(calls[0].url,'https://oauth2.googleapis.com/token');assert.equal(calls[0].options.body.get('client_secret'),client.client_secret);assert.equal(calls[0].options.redirect,'error');
 assert.equal((await exchange(handle,first,result)).status,400);
 assert.equal(response.headers.get('referrer-policy'),'no-referrer');
});

test('refresh proof survives service restart, binds token/client and rotates with refresh tokens',async()=>{
 const handle=createBroker({client,signingKey,fetcher:async()=>Response.json(token())});const session=await begin(handle);const result=new URL((await callback(handle,session)).headers.get('location')).searchParams.get('broker_result');const value=await(await exchange(handle,session,result)).json();
 let calls=0;const restarted=createBroker({client,signingKey,fetcher:async()=>{calls++;return Response.json(token('rotated-refresh'));}});
 const request=(token,proof)=>jsonRequest('/oauth/google/refresh',{refresh_token:token,refresh_proof:proof});
 assert.equal((await restarted(request('another-token',value.refresh_proof))).status,401);assert.equal(calls,0);
 const response=await restarted(request(value.refresh_token,value.refresh_proof));assert.equal(response.status,200);const rotated=await response.json();assert.equal(rotated.refresh_token,'rotated-refresh');assert.notEqual(rotated.refresh_proof,value.refresh_proof);
 const other=createBroker({client:{...client,client_id:'another.apps.googleusercontent.com'},signingKey,fetcher:async()=>{throw new Error('must not call');}});
 assert.equal((await other(request(value.refresh_token,value.refresh_proof))).status,401);
 assert.equal((await restarted(request(rotated.refresh_token,rotated.refresh_proof))).status,200);
});

test('expiry, denial, unavailable configuration and bounded admission are explicit',async()=>{
 let now=1000;const handle=createBroker({client,signingKey,clock:()=>now,maxPending:1});const session=await begin(handle);
 assert.equal((await handle(jsonRequest('/oauth/google/begin',{return_to:'http://pi/api/google/callback',code_challenge:challenge}))).status,429);
 now+=600001;assert.equal((await callback(handle,session)).status,400);
 const next=await begin(handle);const denied=await handle(new Request(publicOrigin+'/oauth/google/callback?'+new URLSearchParams({state:next.state,error:'access_denied'})));assert.equal(denied.status,303);assert.equal(new URL(denied.headers.get('location')).searchParams.get('error'),'access_denied');
 const disabled=createBroker();assert.equal((await disabled(jsonRequest('/oauth/google/begin',{}))).status,503);assert.equal((await(await disabled(new Request(publicOrigin+'/oauth/google/config'))).json()).available,false);
});

test('bad scopes and provider failures never reflect private details',async()=>{
 for(const [status,value,expected] of [[200,{...token(),scope:scopes[0]},'permissions_missing'],[200,{...token(),refresh_token:undefined},'offline_access_missing'],[400,{error:'invalid_grant',error_description:'private-provider-detail'},'reconnect_required'],[500,{error:'private-provider-detail'},'service_unavailable']]){
  const handle=createBroker({client,signingKey,fetcher:async()=>Response.json(value,{status})});const session=await begin(handle);const result=new URL((await callback(handle,session)).headers.get('location')).searchParams.get('broker_result');const response=await exchange(handle,session,result);assert.notEqual(response.status,200);const text=await response.text();assert.ok(text.includes(expected));for(const secret of ['private-provider-detail','fixture-code','fixture-client-secret','fixture-access'])assert.ok(!text.includes(secret));
 }
});

test('untrusted return addresses, browser origins, malformed and oversized input are rejected',async()=>{
 const handle=createBroker({client,signingKey});
 for(const return_to of ['https://attacker.example/api/google/callback','http://192.168.1.1/admin'])assert.equal((await handle(jsonRequest('/oauth/google/begin',{return_to,code_challenge:challenge}))).status,400);
 const request=jsonRequest('/oauth/google/begin',{});request.headers.set('origin','https://attacker.example');assert.equal((await handle(request)).status,403);
 assert.equal((await handle(new Request(publicOrigin+'/oauth/google/refresh',{method:'POST',headers:{'content-type':'application/json'},body:'x'.repeat(32769)}))).status,413);
 assert.equal((await handle(new Request(publicOrigin+'/oauth/google/refresh'))).status,405);
});
