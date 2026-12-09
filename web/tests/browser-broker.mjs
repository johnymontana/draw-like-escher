// Exercise the shipped broker and worker with a synthetic, parameterized storage handler.
// This server uses an isolated origin and replaces only the application command module.
import assert from 'node:assert/strict';
import http from 'node:http';
import { once } from 'node:events';
import { readFile } from 'node:fs/promises';
import { withBrowser } from './browser-driver.mjs';

const assets = new URL('../../dist/web/', import.meta.url);
const policy = JSON.parse(await readFile(new URL('../../vercel.json', import.meta.url)));
const engine = `
function query(db, sql, params) {
  const r=JSON.parse(db.execute(sql, JSON.stringify(params)));
  if(r.error) throw Error(r.error);
  return r.rows;
}
export async function dispatchStorage(db, command, args, id) {
  if(command === 'rows') return query(db,'MATCH (n:Probe) RETURN n.id AS id ORDER BY id',{});
  if(command !== 'save') throw Error('Unknown test command');
  db.begin();
  try {
    query(db,'MERGE (n:Probe {id:$id})',{id});
    if(args.interrupt==='before-commit') {
      await fetch('/test-boundary',{method:'POST',body:args.interrupt});
      await new Promise(()=>{});
    }
    db.commit();
    if(args.interrupt==='after-commit') {
      await fetch('/test-boundary',{method:'POST',body:args.interrupt});
      await new Promise(()=>{});
    }
    return id;
  } catch(error) { db.rollback(); throw error; }
}`;
let boundary;
const server = http.createServer(async (req, res) => {
  try {
    const pathname = new URL(req.url, 'http://localhost').pathname;
    if (pathname === '/test-boundary' && req.method === 'POST') {
      boundary?.();
      res.writeHead(204).end(); return;
    }
    const headers = Object.fromEntries(policy.headers.filter(({source}) => new RegExp('^'+source+'$').test(pathname))
      .flatMap(({headers}) => headers.map(({key,value}) => [key,value])));
    const type = pathname.endsWith('.wasm') ? 'application/wasm' : pathname.endsWith('.js') ? 'text/javascript' : 'text/html';
    Object.assign(headers, {'Content-Type':type});
    let body;
    if (pathname === '/') body='<!doctype html><title>Storage broker exercise</title>';
    else if (pathname === '/storage-engine.js') body=engine;
    else if (/^\/(?:storage-(?:broker|worker)\.js|relate\/[A-Za-z0-9_./-]+)$/.test(pathname) && !pathname.includes('..'))
      body = await readFile(new URL(pathname.slice(1),assets));
    else {res.writeHead(404).end();return;}
    res.writeHead(200,headers).end(body);
  } catch { res.writeHead(500).end(); }
});
server.listen(0,'127.0.0.1'); await once(server,'listening');
const site='http://127.0.0.1:'+server.address().port;
try {
  await withBrowser(site,async ({call,asyncJs}) => {
    const open=()=>call('/url','POST',{url:site});
    const run=(op,params,id)=>asyncJs(`const [name,params,id,done]=arguments;
      import('/storage-broker.js').then(({storageCommand})=>storageCommand(name,params,id)).then(done,e=>done({error:e.message}));`,op,params,id);
    await open();
    const first=await call('/window');
    assert.equal(await run('save',{},'drawing-a'),'drawing-a');
    const {handle:second}=await call('/window/new','POST',{type:'tab'});
    await call('/window','POST',{handle:second}); await open();
    assert.equal(await run('save',{},'drawing-b'),'drawing-b');
    assert.deepEqual(await run('rows',{},'inspect-a'),[{id:'drawing-a'},{id:'drawing-b'}]);
    await call('/window','POST',{handle:first});
    await call('/window','DELETE');
    await call('/window','POST',{handle:second});
    assert.equal(await run('save',{},'drawing-b'),'drawing-b');
    assert.equal(await run('save',{},'drawing-c'),'drawing-c');
    const expected=['drawing-a','drawing-b','drawing-c'];
    assert.deepEqual(await run('rows',{},'inspect-b'),expected.map(id=>({id})));
    for (const phase of ['before-commit','after-commit']) {
      const owner=await call('/window');
      const reached=new Promise(resolve=>{boundary=resolve;});
      await call('/execute/sync','POST',{script:`import('/storage-broker.js').then(({storageCommand}) =>
        storageCommand('save',{interrupt:arguments[0]},arguments[0]));`,args:[phase]});
      await Promise.race([reached,new Promise((_,reject)=>{const t=setTimeout(()=>reject(Error(phase+' timeout')),12000);t.unref()})]);
      const {handle:successor}=await call('/window/new','POST',{type:'tab'});
      await call('/window','POST',{handle:successor}); await open();
      await call('/window','POST',{handle:owner}); await call('/window','DELETE');
      await call('/window','POST',{handle:successor});
      if(phase==='after-commit') expected.push(phase);
      assert.deepEqual(await run('rows',{},'inspect-'+phase),expected.sort().map(id=>({id})));
      assert.equal(await run('save',{},phase),phase);
      if(phase==='before-commit') expected.push(phase);
      assert.deepEqual(await run('rows',{},'retried-'+phase),expected.sort().map(id=>({id})));
    }
  });
  console.log('Two tabs forwarded commands to one persistent graph, recovered the writer and retried without duplication.');
} finally {server.closeAllConnections();server.close();}
