import {createServer} from 'node:http';
import {isIP} from 'node:net';
import {handle} from './relay.mjs';
import {createBroker} from './broker.mjs';
import {configuration} from './configuration.mjs';
import {publicPage,callbackError} from './public.mjs';

let broker;
try {broker=createBroker(configuration());} catch {
  console.error('Paperphase authentication configuration is invalid. Check the mounted secret files.');
  process.exit(1);
}

const port = Number(process.env.PORT || 8080);
const server = createServer(async (incoming, outgoing) => {
  try {
    if(!incoming.url.startsWith('/')||incoming.url.startsWith('//')||incoming.url.length>8192)throw new Error('Invalid request');
    const chunks=[];let size=0;
    for await(const chunk of incoming) {size+=chunk.length;if(size>32768){outgoing.writeHead(413,{'Cache-Control':'no-store'});outgoing.end('Request too large\n');return;}chunks.push(chunk);}
    const body=chunks.length?Buffer.concat(chunks):undefined;
    const request = new Request(new URL(incoming.url, 'http://callback.internal'), {method: incoming.method,headers:incoming.headers,body});
    const forwarded=incoming.headers['x-forwarded-for'];
    const candidate=process.env.TRUST_PROXY==='true'&&typeof forwarded==='string'?forwarded.split(',').at(-1).trim():incoming.socket.remoteAddress;
    const peer=isIP(candidate??'')?candidate:'unknown';
    let response = publicPage(request) ?? await broker(request,peer) ?? handle(request);
    if(new URL(request.url).pathname==='/oauth/google/callback'&&response.status>=400)response=callbackError(response.status);
    outgoing.writeHead(response.status, Object.fromEntries(response.headers));
    outgoing.end(await response.text());
  } catch {
    outgoing.writeHead(400, {'Cache-Control': 'no-store', 'Content-Type': 'text/plain'});
    outgoing.end('Invalid request\n');
  }
});
server.headersTimeout = 10000;
server.requestTimeout = 15000;
server.maxHeadersCount = 32;
server.listen(port, '0.0.0.0', () => console.log(`Paperphase callback listening on port ${port}`));
for (const signal of ['SIGINT', 'SIGTERM']) process.on(signal, () => {broker.close();server.close(() => process.exit(0));});
