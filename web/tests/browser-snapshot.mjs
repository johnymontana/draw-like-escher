import assert from 'node:assert/strict';
import { withBrowser } from './browser-driver.mjs';
const site = process.env.STUDIO_TEST_URL || 'http://127.0.0.1:4173';
await withBrowser(site, async ({ call, asyncJs }) => {
  await call('/url', 'POST', { url: site + '/robots.txt' });
  const res = await asyncJs(`
    const done=arguments[0];(async()=>{
      const s=await import('/library-store.js'),{storageCommand:c}=await import('/storage-broker.js');
      const lesson={id:'mug',version:1,title:'Pot',criteria:[{id:'rim',skill:'ellipse',prompt:'Even rim?'}],transfer:{id:'next',criterion:'rim'}};
      const page=s.newDrawing(lesson,null,'1');
      const canvas=document.createElement('canvas'), photo=await new Promise(ok=>canvas.toBlob(ok,'image/png'));
      const saved=await s.saveDrawing(null,page,photo);
      const v=await c('view'),index=await c('exportIndex',v);
      const bytes=await c('exportPhoto',{...v,digest:index.photoKeys[0]});
      await s.setSetting('concurrent.edit',true);
      let stale=false;
      try{await c('exportPhoto',{...v,digest:index.photoKeys[0]})}catch(e){stale=e.message.includes('changed during export')}
      const current=await s.exportBook();
      const preflight=await s.inspectBook(new Blob([JSON.stringify(current)]));
      await s.setSetting('after.preview',true);
      let refused=false;
      try{await s.restoreBook(preflight)}catch(e){refused=e.message.includes('changed')}
      done({stale,refused,match:await s.sha(bytes)===saved.media.digest,
        count:current.pages.length,encoded:current.media[saved.media.digest].length>0,
        coherent:current.settings['concurrent.edit']&&!current.settings['after.preview'],
        unaffected:await s.getSetting('after.preview')});
    })().catch(e=>done({error:e.message}));
  `);
  assert.deepEqual(res, {
    stale: true,
    refused: true,
    match: true,
    count: 1,
    encoded: true,
    coherent: true,
    unaffected: true,
  });
});
console.log(
  'Original bytes and coherent snapshot verified across a concurrent edit and a stale restore.'
);
