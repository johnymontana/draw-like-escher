import assert from 'node:assert/strict';
import { withBrowser } from './browser-driver.mjs';
const site=process.env.STUDIO_TEST_URL || 'http://127.0.0.1:4173';
await withBrowser(site,async ({call,asyncJs,js,until})=>{
  const go=()=>call('/url','POST',{url:site+'/relate/LICENSE.txt'});
  const read=script=>asyncJs(`const done=arguments[arguments.length-1];(async()=>{const s=await import('/library-store.js');${script}})().then(v=>done({v}),e=>done({error:e.message}));`);
  await go();
  const first=await call('/window');
  assert.deepEqual(await read(`await s.setSetting('sample.count',0);
    const b=await s.exportBook();window.preview=await s.inspectBook(new Blob([JSON.stringify(b)]));return true;`),{v:true});
  async function start(key) {
    await js(`window.race='running';(async()=>{
      const s=await import('/library-store.js');
      for(let n=0;n<50;n++) await s.updateSetting('sample.count',0,p=>p+1);
      await s.setSetting(arguments[0],true);window.race='done';
    })().catch(e=>window.race=e.message);`,key);
  }
  const {handle:second}=await call('/window/new','POST',{type:'tab'});
  await call('/window','POST',{handle:second});await go();
  await start('second');
  await call('/window','POST',{handle:first});await start('first');
  await until(async()=>await js('return window.race')!=='running','Writer failed to finish',90000);
  assert.equal(await js('return window.race'),'done');
  const stale=await read(`await s.restoreBook(window.preview)`);
  assert.match(stale.error,/changed while/);
  await call('/window','DELETE');await call('/window','POST',{handle:second});
  await until(async()=>await js('return window.race')!=='running','Successor failed to finish',90000);
  assert.equal(await js('return window.race'),'done');
  assert.deepEqual(await read(`return await Promise.all([s.getSetting('sample.count'),s.getSetting('first'),s.getSetting('second')]);`),{v:[100,true,true]});
});
console.log('100 competing transactional updates, owner closure, and stale restore rejection passed.');
