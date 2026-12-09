import assert from 'node:assert/strict';
import { readFile, writeFile } from 'node:fs/promises';

// Drive the same import/export operations used by Backup / restore, across real browser processes.
export async function checkExchange({ navigate, call }) {
  const book = JSON.parse(await readFile(process.env.DLE_BROWSER_EXCHANGE_IN, 'utf8'));
  await navigate('/sketchbook/backup');
  const result = await call('/execute/async', 'POST', {
    script: `const [book,extend,done]=arguments;
      (async()=>{
        const s=await import('/library-store.js');
        const inspected=await s.inspectBook(new Blob([JSON.stringify(book)]));
        await s.restoreBook(inspected);
        if(extend){
          const pack=await(await fetch('/data/course.json')).json();
          const l=pack.lessons.find(l=>l.id==='maps-project');
          const page=s.newDrawing(l,null,'B / 16');
          page.caption='Browser contour';page.observation_date='2026-12-01';
          const source=book.pages.find(p=>p.media).media.digest;
          const bytes=Uint8Array.from(atob(book.media[source]),c=>c.charCodeAt(0));
          const photo=new Blob([bytes],{type:book.pages.find(p=>p.media).media.relative_path.endsWith('.png')?'image/png':'image/jpeg'});
          page.framing=[[.1,.1],[.9,.1],[.9,.9],[.1,.9]];
          page.judgment={source:'reader-test',outcome:'observed',observation:'The reader chose the bend.',checked_at_ms:151};
          page.supporting_checks=[{criterion_id:'slope-evidence',criterion_label:'slope evidence',criterion_prompt:l.criteria.find(c=>c.id==='slope-evidence').prompt,skill_id:'contour-spacing',judgment:{source:'geometric-check',outcome:'uncertain',observation:'Equal contour intervals.'}}];
          await s.saveDrawing(null,page,photo);
          await s.answerCheck(page.id,page.judgment,{source:'self-review',outcome:'uncertain',observation:'Check the alternate route.'});
          const old=book.pages.find(p=>p.id!==page.id),current=await s.getPage(page.id);
          await s.saveComparison(old,current,{id:crypto.randomUUID(),earlier:old.id,later:page.id,kind:'general',criterion_key:null,
            reflection:'The fork now stands apart.',comparison:'Compare the turn.',starter:'The outline changed',
            marker:{page:page.id,x:.2,y:.3,image:JSON.stringify([current.media.digest,current.framing])}});
          await s.setSetting('exchange-fixture-extension',{unknown:'preserved'});
          const cards=[...book.pages.map(p=>p.id),page.id];
          await s.setSetting('readerTrials',[
            {id:crypto.randomUUID(),task:'Find the bridge',cards,notes:['Reader turned at the fork']},
            {id:crypto.randomUUID(),task:'Find the viewpoint',cards:[...cards].reverse(),notes:['Reader checked elevation']}]);
          await s.setSetting('terrainProfiles',[{start:[0,0],end:[1,1]},{id:crypto.randomUUID(),start:[0,0],end:[1,1],marks:[{t:.5,site:[.5,.5],kind:'contour',h:120}],revealed:true}]);
          await s.setSetting('tileStudies',{draft:{rotate:false,points:[[0,0],[1,2]]},alternatives:[{id:crypto.randomUUID(),rotate:true,points:[[0,0],[2,3]]}]});
        }
        return await s.exportBook();
      })().then(done,e=>done({error:e.message}));`,
    args: [book, process.env.DLE_EXTEND_EXCHANGE === 'yes'],
  });
  assert.ifError(result.error ? new Error(result.error) : null);
  assert.deepEqual(result.media, book.media);
  assert.equal(
    result.pages.length,
    book.pages.length + (process.env.DLE_EXTEND_EXCHANGE === 'yes' ? 1 : 0)
  );
  for (const page of book.pages) assert.ok(result.pages.some((p) => p.id === page.id));
  const extended = result.pages.find((p) => p.caption === 'Browser contour');
  assert.equal(extended.observation_date, '2026-12-01');
  assert.equal(extended.previous_answers[0].source, 'reader-test');
  assert.equal(extended.previous_answers[0].checked_at_ms, 151);
  assert.equal(extended.judgment.outcome, 'uncertain');
  assert.equal(extended.supporting_checks[0].skill_id, 'contour-spacing');
  assert.equal(result.settings.comparisons[0].marker.x, 0.2);
  assert.equal(result.settings['exchange-fixture-extension'].unknown, 'preserved');
  assert.equal(result.settings.readerTrials.length, 2);
  assert.deepEqual(
    result.settings.readerTrials[1].cards,
    [...result.settings.readerTrials[0].cards].reverse()
  );
  assert.equal(result.settings.terrainProfiles[0].marks, undefined);
  assert.equal(result.settings.terrainProfiles[1].marks[0].h, 120);
  assert.deepEqual(result.settings.tileStudies.alternatives[0].points, [
    [0, 0],
    [2, 3],
  ]);
  assert.deepEqual(extended.framing, [
    [0.1, 0.1],
    [0.9, 0.1],
    [0.9, 0.9],
    [0.1, 0.9],
  ]);
  await writeFile(process.env.DLE_BROWSER_EXCHANGE_OUT, JSON.stringify(result), { flag: 'wx' });
  console.log(
    'Verified ' +
      result.pages.length +
      ' records and ' +
      Object.keys(result.media).length +
      ' media objects from archive v' +
      book.version
  );
}
