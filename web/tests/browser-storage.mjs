import assert from 'node:assert/strict';
import { withBrowser } from './browser-driver.mjs';
const site = process.env.STUDIO_TEST_URL || 'http://127.0.0.1:4173';
await withBrowser(site, async ({ call, asyncJs }) => {
  await call('/timeouts', 'POST', { script: 150000 });
  await call('/url', 'POST', { url: site + '/robots.txt' });
  async function run(source, ...args) {
    const r = await asyncJs(
      'const done=arguments[arguments.length-1];(async()=>{const s=await import("/library-store.js");' +
        source +
        '})().then(value=>done({value}),e=>done({error:e.message,stack:e.stack}));',
      ...args
    );
    assert.ok(!r.error, JSON.stringify(r));
    return r.value;
  }
  const base = await run(`
    const id=n=>'b7faa000-0000-4000-8000-'+String(n).padStart(12,'0');
    const lesson={id:'mug',version:3,title:'Mug',topic:'nature',criteria:[{id:'rim',skill:'ellipse',prompt:'Does it meet?'}],transfer:{id:'cup',criterion:'rim'}};
    const pages=Array.from({length:300},(_,i)=>s.newDrawing(lesson,null,String(i+1),id(i+1),i+1));
    const seen={source:'self-review',outcome:'observed',observation:'The curves meet'};
    for(const p of pages.slice(0,3))p.judgment=seen;
    pages[0].practice_only=true;pages[1].exercise_id='connect';delete pages[1].practice_only;
    const settings={edition:[id(4),id(1)], readerNotes:{[id(4)]:['First trial']}, flows:[[id(1),id(2),id(3)]],terrainProfiles:[],'future.key':{nested:[3,'é']},'web.presentation':{appearance:'contrast'}};
    const book={format:'drawing-studio.exchange',version:1,pages,settings,media:{}};
    await s.restoreBook(await s.inspectBook(new Blob([JSON.stringify(book)])));
    const rows=await s.listPages(), out=await s.exportBook();
    const eligible=s.evidence(rows,p=>s.isPracticeOnly(p,{legacy_rehearsals:[{lesson:'mug',exercises:['connect'],versions:[3]}],lessons:[]}));
    const future={...book,version:99};
    try{await s.inspectBook(new Blob([JSON.stringify(future)]));throw Error('Future format accepted')}
    catch(e){if(!e.message.includes('newer Drawing Studio'))throw e;}
    return {eligible:eligible.get('ellipse').saved.length,count:rows.length,first:rows[0].id,last:rows.at(-1).id,settings:out.settings,outcomes:out.pages.slice(0,3).map(p=>p.judgment.outcome),practice:rows.at(-1).practice_only};
  `);
  assert.equal(base.count, 300);
  assert.equal(base.eligible, 298);
  assert.ok(base.first.endsWith('300'));
  assert.ok(base.last.endsWith('001'));
  assert.deepEqual(base.settings['future.key'], { nested: [3, 'é'] });
  await run(`
    const pixels=document.createElement('canvas');pixels.width=12;pixels.height=8;pixels.getContext('2d').fillRect(1,1,6,3);
    const photo=await new Promise(ok=>pixels.toBlob(ok,'image/png')),draftKey='mug/3/rim';
    const page={...(await s.listPages())[0],id:'d7faa000-0000-4000-8000-000000000999',caption:'Draft ellipse',media:null,framing:null};
    const v=await s.putDraft(draftKey,{page,photo},0);
    if(v!==1)throw Error('draft version');
    try{await s.putDraft(draftKey,{page,photo},0);throw Error('unexpected success')}catch(e){if(!e.message.includes('another tab'))throw e}
    const draft=await s.getDraft(draftKey);
    if(await s.sha(draft.photo)!==await s.sha(photo))throw Error('draft media mismatch');
    await s.setSetting('expected.photo',await s.sha(photo));
  `);
  await call('/url', 'POST', { url: site + '/sketchbook' });
  await run(`
    const k='mug/3/rim',d=await s.getDraft(k);if(d.page.caption!=='Draft ellipse')throw Error('draft lost');
    const p=await s.saveDrawing(k,d.page,d.photo,d.edit_version);
    await s.saveDrawing(k,d.page,d.photo,d.edit_version);
    if(await s.getDraft(k) || (await s.listPages()).length!==301)throw Error('duplicate save or leftover draft');
    if(await s.sha(await s.getPhoto(p))!==await s.getSetting('expected.photo'))throw Error('changed photo');
    await s.finishLearning({lesson_id:'mug',version:3,exercise_id:'cup'},'cup',100,true);
    if((await s.getSetting('finishes')).mug!==100)throw Error('lost guided finish');
    await Promise.all(Array.from({length:6},()=>s.updateSetting('count',0,n=>n+1)));
    if(await s.getSetting('count')!==6)throw Error('concurrent setting mutation lost');
    const edition=await s.getEdition();await s.editEdition(edition[1],-1);
    if((await s.getEdition())[0]!==edition[1])throw Error('order lost');
  `);
  console.log(
    '300-page restore/list, 301-page reopen, original photo, draft version, idempotent capture, ordered settings and concurrent updates passed.'
  );
});
