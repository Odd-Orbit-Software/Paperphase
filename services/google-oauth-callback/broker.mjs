import {createHash, createHmac, randomBytes, timingSafeEqual} from 'node:crypto';
import {localReturn, secureHeaders} from './relay.mjs';

export const scopes = ['https://www.googleapis.com/auth/calendar.calendarlist.readonly', 'https://www.googleapis.com/auth/calendar.events.readonly'];
export const publicOrigin = 'https://auth.paperphase.oddorbit.software';
const callbackPath = '/oauth/google/callback';
const tokenUrl = 'https://oauth2.googleapis.com/token';
const ttl = 600_000;
const maximumBody = 32768;
const clean = (value, maximum) => typeof value === 'string' && value.length > 0 && value.length <= maximum && !/[\x00-\x1f\x7f]/.test(value);
const opaque = prefix => prefix + randomBytes(32).toString('base64url');
const hash = value => createHash('sha256').update(value).digest('hex');
const equal = (a, b) => {const left=Buffer.from(a),right=Buffer.from(b);return left.length===right.length&&timingSafeEqual(left,right);};
class Failure extends Error {
  constructor(status, code) {super(code);this.status=status;this.code=code;}
}
const fail = (status, code) => {throw new Failure(status,code);};
const json = (value, status=200) => new Response(JSON.stringify(value), {status,headers:{...secureHeaders,'Content-Type':'application/json; charset=utf-8'}});
const errors = {
  invalid_request:'This connection request is invalid. Start again from Paperphase.',
  expired_session:'This connection attempt expired. Start again from Paperphase.',
  invalid_session:'This connection attempt is missing or already used. Start again.',
  service_unavailable:'Google connection is temporarily unavailable. Try again later.',
  service_configuration:'The Google connection service needs attention. Try again later.',
  rate_limited:'Too many connection requests. Wait a minute and try again.',
  reconnect_required:'Google access expired or was revoked. Reconnect this account.',
  permissions_missing:'Approve both read-only Calendar permissions to connect.',
  offline_access_missing:'Google did not provide offline access. Connect again and approve access.',
};
function tokenMetadata(value) {
  if (!value || !clean(value.access_token,8192) || !/^bearer$/i.test(value.token_type??'') || !Number.isInteger(value.expires_in) || value.expires_in<1 || value.expires_in>86400) fail(502,'service_unavailable');
  if (value.refresh_token!==undefined && !clean(value.refresh_token,8192)) fail(502,'service_unavailable');
  if (value.scope!==undefined && (typeof value.scope!=='string' || !scopes.every(scope=>value.scope.split(/\s+/).includes(scope)))) fail(403,'permissions_missing');
  return {access_token:value.access_token,refresh_token:value.refresh_token,expires_in:value.expires_in,token_type:'Bearer',scope:value.scope??scopes.join(' ')};
}
async function boundedJson(response, request=false) {
  const chunks=[];let bytes=0;
  for await (const chunk of response.body??[]) {bytes+=chunk.length;if(bytes>maximumBody) fail(request?413:502,request?'invalid_request':'service_unavailable');chunks.push(chunk);}
  try{return JSON.parse(Buffer.concat(chunks).toString('utf8'));}catch{fail(request?400:502,request?'invalid_request':'service_unavailable');}
}

/** Only the operator's shared client/signing key persist; user tokens never do. */
export function createBroker({client=null,signingKey=null,origin=publicOrigin,fetcher=fetch,clock=Date.now,maxPending=256}={}) {
  const base=new URL(origin);
  if(base.protocol!=='https:'||base.username||base.password||base.pathname!=='/'||base.search||base.hash) throw new Error('Invalid public authentication origin');
  origin=base.origin;
  const redirect=origin+callbackPath;
  const configured=client!==null;
  if(configured && (!clean(client.client_id,1024)||!client.client_id.endsWith('.apps.googleusercontent.com')||!clean(client.client_secret,1024)||!Array.isArray(client.redirect_uris)||!client.redirect_uris.includes(redirect)||!Buffer.isBuffer(signingKey)||signingKey.length!==32)) throw new Error('Invalid shared Google configuration');
  const sessions=new Map(),rates=new Map();
  const proof = token => {
    const data=Buffer.from(JSON.stringify({v:1,client:hash(client.client_id),token:hash(token)})).toString('base64url');
    return 'prf1.'+data+'.'+createHmac('sha256',signingKey).update(data).digest('base64url');
  };
  const verifyProof=(credential,token)=>{
    if(!clean(credential,2048)) fail(401,'reconnect_required');
    const parts=credential.split('.');if(parts.length!==3||parts[0]!=='prf1'||!/^[A-Za-z0-9_-]+$/.test(parts[1])||!/^[A-Za-z0-9_-]{43}$/.test(parts[2])) fail(401,'reconnect_required');
    const signature=createHmac('sha256',signingKey).update(parts[1]).digest('base64url');if(!equal(signature,parts[2])) fail(401,'reconnect_required');
    let value;try{value=JSON.parse(Buffer.from(parts[1],'base64url').toString('utf8'));}catch{fail(401,'reconnect_required');}
    if(value.v!==1||value.client!==hash(client.client_id)||value.token!==hash(token)) fail(401,'reconnect_required');
  };
  function prune() {
    const now=clock();for(const [state,session] of sessions)if(session.expires<=now)sessions.delete(state);
    for(const [key,window] of rates)if(window.until<=now)rates.delete(key);
  }
  function limit(peer,path) {
    const key=path+':'+peer;let window=rates.get(key);
    if(!window){if(rates.size>=2048)fail(429,'rate_limited');window={count:0,until:clock()+60000};rates.set(key,window);}
    if(++window.count>(path.endsWith('/begin')?30:120))fail(429,'rate_limited');
  }
  async function tokens(grant) {
    let response;try {
      response=await fetcher(tokenUrl,{method:'POST',redirect:'error',signal:AbortSignal.timeout(10000),headers:{'Content-Type':'application/x-www-form-urlencoded'},body:new URLSearchParams({...grant,client_id:client.client_id,client_secret:client.client_secret})});
    }catch{fail(503,'service_unavailable');}
    const value=await boundedJson(response);
    if(!response.ok){if(value.error==='invalid_grant')fail(401,'reconnect_required');if(['invalid_client','unauthorized_client'].includes(value.error))fail(503,'service_configuration');fail(503,'service_unavailable');}
    return tokenMetadata(value);
  }
  async function api(request,path,peer) {
    if(request.method!=='POST')return json({error:'invalid_request',message:errors.invalid_request},405);
    if(!configured)fail(503,'service_unavailable');
    if(request.headers.has('origin')&&request.headers.get('origin')!==origin)fail(403,'invalid_request');
    if(!(request.headers.get('content-type')??'').toLowerCase().startsWith('application/json'))fail(415,'invalid_request');
    limit(peer,path);
    const body=await boundedJson(request,true);
    if(!body||typeof body!=='object'||Array.isArray(body))fail(400,'invalid_request');
    if(path.endsWith('/begin')) {
      if(Object.keys(body).some(key=>!['return_to','code_challenge'].includes(key))||!/^[A-Za-z0-9_-]{43}$/.test(body.code_challenge??''))fail(400,'invalid_request');
      let target;try{target=localReturn(body.return_to);}catch{fail(400,'invalid_request');}
      if(sessions.size>=maxPending)fail(429,'rate_limited');
      const state=opaque('ppg1_'),capability=opaque('ppc1_');
      sessions.set(state,{capability:hash(capability),challenge:body.code_challenge,returnTo:target.href,expires:clock()+ttl,ticket:null,code:null});
      const auth=new URL('https://accounts.google.com/o/oauth2/v2/auth');
      auth.search=new URLSearchParams({client_id:client.client_id,redirect_uri:redirect,response_type:'code',scope:scopes.join(' '),access_type:'offline',prompt:'consent select_account',state,code_challenge:body.code_challenge,code_challenge_method:'S256'}).toString();
      return json({protocol:1,state,capability,url:auth.href,expires_in:600});
    }
    if(path.endsWith('/exchange')) {
      if(Object.keys(body).some(key=>!['state','result','code_verifier'].includes(key))||!clean(body.state,128)||!clean(body.result,128)||!/^[A-Za-z0-9._~-]{43,128}$/.test(body.code_verifier??''))fail(400,'invalid_request');
      const session=sessions.get(body.state);if(!session)fail(400,'expired_session');
      const credential=(request.headers.get('authorization')??'').match(/^Bearer (ppc1_[A-Za-z0-9_-]{43})$/)?.[1];
      if(!credential||!equal(hash(credential),session.capability)||!equal(createHash('sha256').update(body.code_verifier).digest('base64url'),session.challenge))fail(401,'invalid_session');
      if(!session.ticket||!equal(body.result,session.ticket)||!session.code)fail(400,'invalid_session');
      sessions.delete(body.state);
      const value=await tokens({grant_type:'authorization_code',code:session.code,code_verifier:body.code_verifier,redirect_uri:redirect});
      if(!value.refresh_token)fail(403,'offline_access_missing');
      return json({...value,refresh_proof:proof(value.refresh_token)});
    }
    if(Object.keys(body).some(key=>!['refresh_token','refresh_proof'].includes(key))||!clean(body.refresh_token,8192))fail(400,'invalid_request');
    verifyProof(body.refresh_proof,body.refresh_token);
    const value=await tokens({grant_type:'refresh_token',refresh_token:body.refresh_token});
    const refresh=value.refresh_token??body.refresh_token;
    return json({...value,refresh_token:refresh,refresh_proof:proof(refresh)});
  }
  const sweep=setInterval(prune,1000);sweep.unref();
  const handle=async function(request,peer='unknown') {
    const url=new URL(request.url);prune();
    try {
      if(url.pathname==='/oauth/google/config') {
        if(request.method!=='GET')fail(405,'invalid_request');
        return json({protocol:1,available:configured,privacy_url:origin+'/privacy',scopes});
      }
      if(['/oauth/google/begin','/oauth/google/exchange','/oauth/google/refresh'].includes(url.pathname))return await api(request,url.pathname,peer);
      if(url.pathname!==callbackPath||!url.searchParams.get('state')?.startsWith('ppg1_'))return null;
      if(request.method!=='GET'||url.href.length>8192)fail(400,'invalid_request');
      for(const name of ['state','code','error'])if(url.searchParams.getAll(name).length>1)fail(400,'invalid_request');
      const state=url.searchParams.get('state'),session=sessions.get(state);if(!session)fail(400,'expired_session');
      const code=url.searchParams.get('code'),error=url.searchParams.get('error');
      if((code===null)===(error===null)||code!==null&&!clean(code,4096)||error!==null&&!/^[a-z_]{1,128}$/.test(error))fail(400,'invalid_request');
      const target=localReturn(session.returnTo);target.searchParams.set('state',state);
      if(error!==null){sessions.delete(state);target.searchParams.set('error',error);}
      else {
        if(session.code&&session.code!==code)fail(400,'invalid_session');
        session.code=code;session.ticket??=opaque('ppr1_');target.searchParams.set('broker_result',session.ticket);
      }
      return new Response(null,{status:303,headers:{...secureHeaders,Location:target.href}});
    }catch(error){
      const safe=error instanceof Failure?error:new Failure(503,'service_unavailable');
      return json({error:safe.code,message:errors[safe.code]??errors.invalid_request},safe.status);
    }
  };
  handle.close=()=>{clearInterval(sweep);sessions.clear();rates.clear();};
  return handle;
}
