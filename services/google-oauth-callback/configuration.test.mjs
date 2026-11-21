import {test} from 'node:test';
import assert from 'node:assert/strict';
import {mkdtempSync,writeFileSync,rmSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {configuration} from './configuration.mjs';
import {createBroker,publicOrigin} from './broker.mjs';
import {publicPage,callbackError} from './public.mjs';

test('shared configuration reads private files and fails closed on incomplete or installed clients',t=>{
 const directory=mkdtempSync(join(tmpdir(),'paperphase-auth-test-'));t.after(()=>rmSync(directory,{recursive:true,force:true}));
 const client=join(directory,'client.json'),key=join(directory,'signing');
 const value={web:{client_id:'fixture.apps.googleusercontent.com',client_secret:'fixture-secret',redirect_uris:[publicOrigin+'/oauth/google/callback']}};
 writeFileSync(client,JSON.stringify(value),{mode:0o600});writeFileSync(key,Buffer.alloc(32,7).toString('base64')+'\n',{mode:0o600});
 assert.deepEqual(configuration({}),{origin:publicOrigin});assert.throws(()=>configuration({GOOGLE_CLIENT_FILE:client}));
 const env={GOOGLE_CLIENT_FILE:client,BROKER_SIGNING_KEY_FILE:key};
 const broker=createBroker(configuration(env));broker.close();
 writeFileSync(key,'bad-key');assert.throws(()=>configuration(env));writeFileSync(key,Buffer.alloc(32,7).toString('base64'));
 writeFileSync(client,JSON.stringify({installed:value.web}));assert.throws(()=>configuration(env));
 writeFileSync(client,JSON.stringify({web:{...value.web,redirect_uris:['https://attacker.example/callback']}}));assert.throws(()=>createBroker(configuration(env)));
});

test('public help and privacy pages have local styles, no tracking and a safe callback error',async()=>{
 for(const path of ['/','/privacy','/style.css']){
  const response=publicPage(new Request(publicOrigin+path));assert.equal(response.status,200);assert.equal(response.headers.get('referrer-policy'),'no-referrer');assert.equal(response.headers.get('cache-control'),'no-store');assert.ok(response.headers.get('content-security-policy').includes("frame-ancestors 'none'"));
  const text=await response.text();assert.ok(text.length>100);assert.ok(!text.includes('<script'));if(path!=='/style.css')assert.ok(text.includes('https://github.com/Odd-Orbit-Software/Paperphase/issues'));
 }
 assert.equal(publicPage(new Request(publicOrigin+'/privacy',{method:'POST'})).status,405);
 assert.equal(await publicPage(new Request(publicOrigin+'/privacy',{method:'HEAD'})).text(),'');
 const error=await callbackError().text();assert.ok(error.includes('start a fresh connection'));assert.ok(!error.includes('fixture-secret'));
});
