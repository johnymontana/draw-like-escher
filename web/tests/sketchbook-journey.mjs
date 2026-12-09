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
  const seeded = await read(`(async()=>{
    const pack=await (await fetch('/data/course.json')).json();
    const l=pack.lessons.find(l=>l.id==='maps-project');
    const first=store.newDrawing(l,null,'Map A'),next=store.newDrawing(l,null,'Map B');
    const photo=new Blob([Uint8Array.from(atob('iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAusB9Wl6eQAAAABJRU5ErkJggg=='),c=>c.charCodeAt(0))],{type:'image/png'});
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
  assert.equal(notes[0].reflection, 'The bridge now turns north.');
  assert.equal(notes[0].marker.x, 0.5);
  assert.ok(notes[0].starter);
  assert.equal(notes[0].kind, 'criterion');
  await navigate('/sketchbook/page/' + a);
  await press('Edit saved page');
  await until(modal, 'Page editor absent');
  await js(
    `const field=[...document.querySelectorAll('dialog label')].find(x=>x.firstChild.textContent==='Caption');field.querySelector('input').value='Edited map';`
  );
  await press('Cancel editing');
  assert.equal((await read('await store.getPage(' + JSON.stringify(a) + ')')).caption, 'First map');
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
  assert.deepEqual(await read("await store.getSetting('comparisons',[])"), []);
  assert.equal(await read('!!await store.getPage(' + JSON.stringify(a) + ')'), false);
  assert.equal(
    await read('!!await store.getOriginal(await store.getPage(' + JSON.stringify(b) + '))'),
    true
  );
}
