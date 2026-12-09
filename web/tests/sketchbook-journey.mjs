import assert from 'node:assert/strict';

export async function checkSketchbookJourney({ navigate, js, press, until, body, call }) {
  const modal = () => js('return !!document.querySelector("dialog.book-capture[open]")');
  const enterCaption = (value) =>
    js(
      `
    const input = [...document.querySelectorAll('dialog label')].find(l=>l.firstChild.textContent==='Caption').querySelector('input');
    input.value = arguments[0]; input.dispatchEvent(new Event('input',{bubbles:true}));`,
      value
    );
  const read = (expression) =>
    call('/execute/async', 'POST', {
      script: `const done=arguments[0]; (async()=>{const store=await import('/library-store.js');return ${expression}})().then(done,e=>done({error:e.message}))`,
      args: [],
    });
  const lesson = '/lesson/mug/first-draft';
  await navigate(lesson);
  for (const close of ['button', 'escape']) {
    await press('Record drawing');
    await until(modal, 'Capture did not open');
    if (close === 'button') await press('Return to drawing');
    else
      await call('/actions', 'POST', {
        actions: [
          {
            type: 'key',
            id: 'esc',
            actions: [
              { type: 'keyDown', value: '\uE00C' },
              { type: 'keyUp', value: '\uE00C' },
            ],
          },
        ],
      });
    await until(async () => !(await modal()), 'Pristine capture did not close');
    assert.deepEqual(await read('await store.listDrafts()'), []);
  }
  await press('Record drawing');
  await until(modal, 'Capture did not open');
  await enterCaption('Private linocut study');
  await press('Save drawing');
  await until(async () => (await body()).includes('View saved page'), 'Missing receipt');
  await press('View saved page');
  await until(
    async () => (await body()).includes('Compare with another drawing'),
    'Missing page actions'
  );
  await press('Compare with another drawing');
  await until(
    async () => (await body()).includes('Draw this study again'),
    'Missing single-page action'
  );
  await press('Draw this study again');
  await until(
    async () =>
      js(
        'return location.pathname.startsWith("/lesson/mug/") && [...document.querySelectorAll("main button")].some(b=>b.textContent.trim() === "Record drawing")'
      ),
    'Missing matching exercise'
  );
  await press('Record drawing');
  await until(modal, 'Capture did not reopen');
  await enterCaption('Draft remains private');
  await press('Return to drawing');
  await until(async () => !(await modal()), 'Draft not kept');
  await navigate('/sketchbook/backup');
  await until(
    async () => (await body()).includes('Export completed drawings'),
    'Missing draft explanation'
  );
  const snapshot = await read('await store.exportBook({completedOnly:true})');
  assert.equal(snapshot.pages.length, 1);
  assert.equal(snapshot.pages[0].caption, 'Private linocut study');
  await press('Export completed drawings');
  assert.equal((await read('await store.listDrafts()')).length, 1);
  await press('Discard draft');
  await call('/alert/dismiss', 'POST', {});
  assert.equal((await read('await store.listDrafts()')).length, 1);
  await navigate('/sketchbook?q=Private%20linocut');
  await until(
    () => js('return !location.search.includes("Private")'),
    'Legacy private query retained'
  );
  assert.equal(
    await js('return document.querySelector("input[type=search]").value'),
    'Private linocut'
  );
  await js('document.querySelector(".book-card").click()');
  await until(async () => (await body()).includes('Compare with another drawing'), 'Page missing');
  assert.equal(await js('return location.href.includes("linocut")'), false);
  await call('/back', 'POST', {});
  await until(
    () => js('return document.querySelector("input[type=search]")?.value==="Private linocut"'),
    'Back lost the filter'
  );
  // Resume the first learner's unfinished second attempt and compare two actual paper records.
  await navigate(lesson);
  await press('Record drawing');
  await until(modal, 'Second paper attempt did not resume');
  await enterCaption('The handle after tracing the gap');
  await press('Save drawing');
  await until(async () => (await body()).includes('View saved page'), 'Second receipt missing');
  await press('View saved page');
  await until(
    async () => (await body()).includes('Compare with another drawing'),
    'Second sheet missing'
  );
  await press('Compare with another drawing');
  await until(() => js("return !!document.querySelector('.book-card')"), 'First attempt missing');
  await js("document.querySelector('.book-card').click()");
  await until(
    () => js("return !!document.querySelector('.book-check textarea')"),
    'Comparison did not open'
  );
  await js(
    "document.querySelector('.book-check textarea').value='The second handle has a narrower gap.'"
  );
  await press('Reveal comparison');
  await press('Keep this note');
  await until(
    async () => (await body()).includes('Earlier comparison notes'),
    'Mug comparison was lost'
  );
  const mugNote = (await read("await store.getSetting('comparisons',[])"))[0];
  assert.equal(mugNote.reflection, 'The second handle has a narrower gap.');
  assert.notEqual(mugNote.earlier, mugNote.later);
  // Complete the authored closing step and choose the cartography branch from the pin-up.
  await navigate('/lesson/mug/next-study');
  await press('Finish lesson');
  await until(
    () => js("return !!document.querySelector('.learning-pinup')"),
    'Pin-up did not open'
  );
  const mapChoice =
    await js(`const summary=[...document.querySelectorAll('summary')].find(s=>s.textContent==='Choose a study direction');
    summary.parentElement.open=true;
    return [...summary.parentElement.querySelectorAll('small')].find(s=>s.textContent.toLowerCase()==='cartography')?.parentElement.querySelector('button').textContent`);
  assert.ok(mapChoice, 'Missing authored cartography branch');
  await press(mapChoice);
  await until(
    () => js("return location.pathname.startsWith('/lesson/maps-')"),
    'Chosen branch did not open'
  );
  assert.equal(await read("await store.getSetting('studyBranch')"), 'maps');
  // Advance the browser document's clock ten days while preserving the original completion evidence.
  const clock = await call('/goog/cdp/execute', 'POST', {
    cmd: 'Page.addScriptToEvaluateOnNewDocument',
    params: {
      source: 'const studioRealNow=Date.now.bind(Date);Date.now=()=>studioRealNow()+10*86400000;',
    },
  });
  try {
    await navigate('/desk');
    await until(
      async () => (await body()).includes('Return to The shape inside a handle'),
      'Late invitation missing'
    );
    await press('Try the independent drawing');
    await until(
      () =>
        js(
          "return location.pathname==='/lesson/mug/chair-arm' && !!document.querySelector('.learning-session')"
        ),
      'Wrong independent return'
    );
    await press('Record drawing');
    await until(modal, 'Late independent capture missing');
    await enterCaption('A chair arm ten days later');
    await press('Save drawing');
    await until(
      async () => (await body()).includes('View saved page'),
      'Late return receipt missing'
    );
    await navigate('/desk');
    assert.doesNotMatch(await body(), /Return to The shape inside a handle/);
    assert.equal(await read("await store.getSetting('studyBranch')"), 'maps');
  } finally {
    await call('/goog/cdp/execute', 'POST', {
      cmd: 'Page.removeScriptToEvaluateOnNewDocument',
      params: clock,
    });
  }
  const seeded = await read(`(async()=>{
    const pack=await (await fetch('/data/course.json')).json();
    const l=pack.lessons.find(l=>l.id==='maps-project');
    const first=store.newDrawing(l,null,'Map A'),next=store.newDrawing(l,null,'Map B');
    const canvas=document.createElement('canvas');canvas.width=20;canvas.height=20;
    const pencil=canvas.getContext('2d');pencil.fillStyle='#fff';pencil.fillRect(0,0,20,20);pencil.fillStyle='#444';pencil.fillRect(6,2,2,13);
    const photo=await new Promise(done=>canvas.toBlob(done,'image/png'));
    first.caption='First map'; first.observation_date='2026-11-13';first.captured_at_ms=1000;
    next.caption='Second map';next.observation_date='2026-11-12';next.captured_at_ms=2000;
    first.judgment={source:'reader-test',outcome:'observed',observation:'The reader reached the fork.'};
    first.supporting_checks=[{criterion_id:'slope-evidence',criterion_label:'slope evidence',criterion_prompt:l.criteria.find(c=>c.id==='slope-evidence').prompt,skill_id:'contour-spacing',judgment:{source:'geometric-check',outcome:'uncertain',observation:'The intervals look similar.'}}];
    await store.saveDrawing(null,first,photo);await store.saveDrawing(null,next,photo);
    return [first.id,next.id];
  })()`);
  assert.ok(Array.isArray(seeded), JSON.stringify(seeded));
  const [a, b] = seeded;
  await navigate('/sketchbook/page/' + a);
  assert.match(await body(), /Observed 2026-11-13/);
  assert.match(await body(), /Reader test/);
  await press('Correct this check');
  await js(`const box=document.querySelector('.book-check');box.querySelectorAll('select')[1].value='uncertain';
    box.querySelector('textarea').value='The branch needs another trial.';`);
  await press('Keep answer');
  await until(async () => (await body()).includes('Earlier answers'), 'Check history missing');
  const corrected = await read('await store.getPage(' + JSON.stringify(a) + ')');
  assert.equal(corrected.previous_answers.length, 1);
  assert.equal(corrected.previous_answers[0].source, 'reader-test');
  assert.equal(corrected.judgment.outcome, 'uncertain');
  assert.ok(corrected.judgment.checked_at_ms);
  const seedStore = await read('await store.exportBook({completedOnly:true})');
  assert.equal(seedStore.version, 2);
  await navigate('/sketchbook/compare/' + a + '/' + b);
  assert.match(await body(), /Ordered by observation date/);
  await js(`document.querySelector('.book-check textarea').value='Distinct river bend';
    const sel=document.querySelector('.book-check select');sel.selectedIndex=1;sel.dispatchEvent(new Event('change'));
    document.querySelector('.book-check details').open=true;`);
  await press('Mark this position');
  await press('Reveal comparison');
  assert.equal(
    await js("return document.querySelector('.book-check textarea').value"),
    'Distinct river bend'
  );
  await js("document.querySelector('.book-check textarea').value='The bridge now turns north.'");
  await press('Keep this note');
  await until(async () => (await body()).includes('Earlier comparison notes'), 'Comparison absent');
  const notes = await read("await store.getSetting('comparisons',[])");
  const mapNote = notes.find((n) => n.earlier === a || n.later === a);
  assert.equal(mapNote.reflection, 'The bridge now turns north.');
  assert.equal(mapNote.marker.x, 0.5);
  assert.ok(mapNote.starter);
  assert.equal(mapNote.kind, 'criterion');
  const nativeSafe = await read(`(async()=>{
    const source=await store.getPage(${JSON.stringify(a)});
    const same=await store.editPage(source,{caption:'First map corrected'});
    let conflict=false;
    try { await store.editPage(source,{caption:'Lost overwrite'}); } catch { conflict=true; }
    let bad=false;
    try { await store.editPage(same,{},new Blob(['invalid picture'])) } catch {bad=true;}
    const stored=await store.getPage(source.id);
    return conflict && bad && stored.caption==='First map corrected' && stored.media.digest===source.media.digest;
  })()`);
  assert.equal(nativeSafe, true, 'Stale edit or bad media modified the saved drawing');
  await navigate('/sketchbook/page/' + a);
  await press('Edit saved page');
  await until(modal, 'Page editor absent');
  await js(
    `const field=[...document.querySelectorAll('dialog label')].find(x=>x.firstChild.textContent==='Caption');field.querySelector('input').value='Edited map';`
  );
  await press('Cancel editing');
  assert.equal(
    (await read('await store.getPage(' + JSON.stringify(a) + ')')).caption,
    'First map corrected'
  );
  await press('Edit saved page');
  await until(modal, 'Page editor absent');
  await press('Remove photo');
  await js(`document.querySelector("dialog label input").value='Edited map'`);
  await press('Save page changes');
  await until(async () => (await body()).includes('Edited map'), 'Page edit did not publish');
  const edited = await read('await store.getPage(' + JSON.stringify(a) + ')');
  assert.equal(edited.id, a);
  assert.equal(edited.media, null);
  assert.equal(edited.judgment.previous_image, true);
  assert.equal(edited.observation_date, '2026-11-13');
  const checkOriginal = await read(
    '!!await store.getOriginal(await store.getPage(' + JSON.stringify(b) + '))'
  );
  assert.equal(checkOriginal, true);
  await press('Delete drawing…');
  await until(modal, 'Deletion preview absent');
  await press('Keep drawing');
  assert.ok((await read('await store.getPage(' + JSON.stringify(a) + ')')).id);
  await press('Delete drawing…');
  await until(modal, 'Deletion preview absent');
  await press('Delete this drawing');
  await until(
    async () => js('return location.pathname==="/sketchbook"'),
    'Deletion stayed on stale page'
  );
  assert.deepEqual(await read("await store.getSetting('comparisons',[])"), [mugNote]);
  assert.equal(await read('!!await store.getPage(' + JSON.stringify(a) + ')'), false);
  assert.equal(
    await read('!!await store.getOriginal(await store.getPage(' + JSON.stringify(b) + '))'),
    true
  );
  await navigate('/lesson/maps-project/second-reader');
  await press('Record drawing');
  await until(modal, 'Map record form did not open');
  await js(`document.querySelector('dialog details').open=true; const checks=[...document.querySelectorAll('dialog .book-fields')];
    if (checks.length!==2) throw Error('Expected independent route and slope checks');
    checks[0].querySelectorAll('select')[0].value='reader-test';
    checks[0].querySelectorAll('select')[1].value='observed';
    checks[0].querySelector('textarea').value='The reader followed my branch.';
    checks[1].querySelectorAll('select')[1].value='uncertain';
    checks[1].querySelector('textarea').value='No clear estimate of the second flank.';`);
  // Deliver a synthetic transport error after the real worker has committed a page.
  // Replace only that response; draft saves and all graph writes use the production path.
  await js(`const original=Worker.prototype.postMessage;
    Worker.prototype.postMessage=function(message,...args) {
      if(message.command==='commit' && message.args.changes.some(c=>c.table==='pages' && c.value)){
        const worker=this, reply=this.onmessage;
        Worker.prototype.postMessage=original;
        this.onmessage=function(event) {
          if(event.data.id!==message.id || event.data.error) return reply.call(worker,event);
          worker.onmessage=reply;
          return reply.call(worker,{data:{...event.data,error:'Interrupted after durable page save.'}});
        };
      }
      return original.call(this,message,...args);
    };`);
  await press('Save drawing');
  await until(
    () => js("return document.body.textContent.includes('Interrupted after durable page save.')"),
    'Test did not interrupt the page receipt'
  );
  const beforeRetry = await read(
    "(await store.listPages()).find(p=>p.supporting_checks?.some(c=>c.judgment.observation==='No clear estimate of the second flank.'))"
  );
  assert.ok(beforeRetry.judgment.checked_at_ms);
  assert.ok(beforeRetry.supporting_checks[0].judgment.checked_at_ms);
  await press('Save drawing');
  await until(async () => (await body()).includes('View saved page'), 'No map receipt');
  assert.deepEqual(
    await read('await store.getPage(' + JSON.stringify(beforeRetry.id) + ')'),
    beforeRetry
  );
  assert.equal(
    await read(
      '(await store.listPages()).filter(p=>p.id===' + JSON.stringify(beforeRetry.id) + ').length'
    ),
    1
  );
  await press('View saved page');
  await until(
    async () => (await body()).includes('No clear estimate'),
    'Supporting result missing'
  );
  await press('Review this drawing');
  await until(
    async () => (await body()).includes('No clear estimate'),
    'Review lost supporting check'
  );
  const cross = await read(`(async()=>{
    const rows=await store.listPages(), mug=rows.find(p=>p.lesson_id==='mug'), map=rows.find(p=>p.lesson_id==='maps-project'&&!p.media);
    return [mug.id,map.id];
  })()`);
  await navigate('/sketchbook/compare/' + cross.join('/'));
  assert.match(await body(), /general observation/);
  await js("document.querySelector('.book-check textarea').value='The turn reads sooner.'");
  await press('Reveal comparison');
  await press('Keep this note');
  await until(async () => (await body()).includes('Earlier comparison notes'), 'Paper note absent');
  const general = (await read("await store.getSetting('comparisons',[])")).filter(
    (n) => n.id !== mugNote.id
  );
  assert.equal(general[0].kind, 'general');
  assert.equal(general[0].criterion_key, null);
  assert.equal(general[0].marker, null);
}
