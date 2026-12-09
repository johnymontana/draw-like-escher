// Update the static release at the same origin and cold-open the active book offline.
import assert from 'node:assert/strict';
import http from 'node:http';
import { readFile } from 'node:fs/promises';
import { once } from 'node:events';
import { withBrowser } from './browser-driver.mjs';

const built = new URL('../../dist/web/', import.meta.url);
const info = JSON.parse(await readFile(new URL('offline.json',built)));
const worker = await readFile(new URL('sw.js',built),'utf8');
const assets = new Set(info.assets.map(({url})=>url));
const policy = JSON.parse(await readFile(new URL('../../vercel.json',import.meta.url)));
const mime={js:'text/javascript',wasm:'application/wasm',json:'application/json',html:'text/html',css:'text/css',png:'image/png',jpg:'image/jpeg',svg:'image/svg+xml',ttf:'font/ttf'};
const traffic=[];
let mode='old';
const server=http.createServer(async(req,res)=>{
  const raw=req.url;
  const privateBytes=[];
  for await (const bytes of req) privateBytes.push(bytes);
  traffic.push([raw,req.headers.referer,Buffer.concat(privateBytes).toString()]);
  try {
    if (mode==='disconnected') { res.destroy(); return; }
    const pathname=new URL(raw,'http://localhost').pathname;
    const file = !assets.has(pathname) && /^(?:\/$|\/(?:lesson|sketchbook|desk)(?:\/|$))/.test(pathname) ? '/index.html' : pathname;
    const extra = Object.fromEntries(policy.headers.filter(({source})=>new RegExp('^'+source+'$').test(pathname)).flatMap(r=>r.headers.map(({key,value})=>[key,value])));
    const revision=mode==='old'?info.version:mode.padEnd(info.version.length,'1');
    let bytes;
    if(file==='/offline.json')bytes=JSON.stringify({...info,version:revision});
    else if(file==='/sw.js')bytes=worker.replaceAll(info.version,revision);
    else if(!assets.has(file)){res.writeHead(404).end();return;}
    else if(file==='/relate/relate_bg.wasm' && mode==='corrupt')bytes=Buffer.from('wrong edition');
    else if(file==='/data/library-queries.json' && mode==='interrupted'){res.writeHead(503).end();return;}
    else bytes=await readFile(new URL(file.slice(1),built));
    res.writeHead(200,{'Content-Type':mime[file.split('.').pop()]||'application/octet-stream','Cache-Control':'no-cache',...extra}).end(bytes);
  } catch {res.writeHead(500).end();}
});
server.listen(0,'127.0.0.1'); await once(server,'listening');
const site='http://127.0.0.1:'+server.address().port;
const id='c0a1f00d-a589-41b5-a5d3-455a5b123410', caption='offline private texture study 83154';
try {
  await withBrowser(site,async({call,js,asyncJs,until,restart})=>{
    await call('/timeouts','POST',{script:120000});
    const go=path=>call('/url','POST',{url:site+path});
    async function run(source,...args) {
      const result=await asyncJs('const done=arguments[arguments.length-1];(async()=>{'+source+'})().then(value=>done({value}),e=>done({error:String(e)}));',...args);
      assert.ok(!result.error,result.error);return result.value;
    }
    await go('/lesson/mug/first-draft');
    await until(()=>js('return !!navigator.serviceWorker.controller && !!document.querySelector("main h1")'),'Initial course failed');
    await run(`return await new Promise((resolve,reject)=>{
      const port=new MessageChannel();port.port1.onmessage=({data})=>data.error?reject(Error(data.error)):resolve(data);
      navigator.serviceWorker.controller.postMessage('download-course',[port.port2]); });`);
    for (mode of ['corrupt','interrupted']) {
      const state=await run(`const reg=await navigator.serviceWorker.getRegistration();
        const terminal=new Promise(resolve=>reg.addEventListener('updatefound',()=>{
          const w=reg.installing;w.addEventListener('statechange',()=>{if(['redundant','installed'].includes(w.state))resolve(w.state)});},{once:true}));
        await reg.update();return terminal;`);
      assert.equal(state,'redundant',mode);
      assert.equal(await run(`return !!await(await caches.open('drawing-studio-course-'+arguments[0])).match('/__studio_offline_complete__')`,info.version),true);
    }
    mode='disconnected';
    // Restart the whole browser with the same disposable profile. The HTTP server
    // stops serving bytes before the old process dies, including background workers.
    await restart();
    await call('/goog/cdp/execute','POST',{cmd:'Network.enable',params:{}});
    await call('/goog/cdp/execute','POST',{cmd:'Network.emulateNetworkConditions',params:{offline:true,latency:0,downloadThroughput:0,uploadThroughput:0}});
    await go('/lesson/mug/first-draft');
    const digest=await run(`
      const s=await import('/library-store.js'),pack=await(await fetch('/data/course.json')).json(),unit=pack.lessons.find(l=>l.id==='mug');
      const c=document.createElement('canvas');c.width=c.height=37; const cx=c.getContext('2d');cx.fillStyle='#e0a72b';cx.fillRect(0,0,37,37);
      const photo=await new Promise(ok=>c.toBlob(ok));
      const p=s.newDrawing(unit,unit.steps[0],'14',arguments[0]);p.caption=arguments[1];
      const saved=await s.saveDrawing(null,p,photo);return [await s.sha(photo),saved.id];`,id,caption);
    assert.equal(digest[1],id);
    await go('/sketchbook/page#drawing='+id);
    await until(()=>js('return document.querySelector("main")?.innerText.includes(arguments[0])',caption),'Offline saved page missing');
    const got=await run(`const s=await import('/library-store.js');const p=await s.getPage(arguments[0]);return s.sha(await s.getPhoto(p));`,id);
    assert.equal(got,digest[0]);
    const keys=await run(`return (await Promise.all((await caches.keys()).map(async k=>{const c=await caches.open(k);return (await c.keys()).map(x=>x.url)}))).flat();`);
    for (const key of keys) {
      const path=new URL(key).pathname;
      assert.ok(assets.has(path)||['/offline.json','/__studio_offline_complete__'].includes(path),path);
    }
    for (const value of [id,caption,digest[0]]) {
      assert.ok(!JSON.stringify(keys).includes(value),'Private value in course cache');
      assert.ok(!JSON.stringify(traffic).includes(value),'Private value in HTTP traffic');
    }
  });
  console.log('Offline photo, hash, reload, corrupt WASM/rejected update, interrupted update and public cache privacy passed.');
} finally {server.closeAllConnections();server.close();}
