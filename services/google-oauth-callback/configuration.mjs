import {readFileSync} from 'node:fs';
import {publicOrigin} from './broker.mjs';

export function configuration(env=process.env) {
  const origin=env.PAPERPHASE_AUTH_ORIGIN||publicOrigin;
  if(!env.GOOGLE_CLIENT_FILE&&!env.BROKER_SIGNING_KEY_FILE)return {origin};
  if(!env.GOOGLE_CLIENT_FILE||!env.BROKER_SIGNING_KEY_FILE)throw new Error('Both shared authentication secrets are required');
  const raw=readFileSync(env.GOOGLE_CLIENT_FILE);if(raw.length>32768)throw new Error('Shared Google configuration exceeds budget');
  const value=JSON.parse(raw.toString('utf8'));
  if(!value.web||value.installed)throw new Error('Shared authentication needs a Google Web application client');
  const encoded=readFileSync(env.BROKER_SIGNING_KEY_FILE);if(encoded.length>128)throw new Error('Invalid broker signing key');
  const text=encoded.toString('utf8').trim();
  if(!/^[A-Za-z0-9+/]{43}=$/.test(text))throw new Error('Broker signing key must be 32 base64-encoded bytes');
  const signingKey=Buffer.from(text,'base64');if(signingKey.length!==32)throw new Error('Invalid broker signing key');
  return {origin,client:value.web,signingKey};
}
