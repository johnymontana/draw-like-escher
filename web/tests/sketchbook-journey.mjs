import assert from 'node:assert/strict';

export async function checkSketchbookJourney({ navigate, js, press, until, body, call }) {
  const modal = () => js('return !!document.querySelector("dialog.book-capture[open]")');
  const enterCaption = (value) => js(`
    const input = [...document.querySelectorAll('dialog label')].find(l=>l.firstChild.textContent==='Caption').querySelector('input');
    input.value = arguments[0]; input.dispatchEvent(new Event('input',{bubbles:true}));`, value);
  const read = (expression) => call('/execute/async', 'POST', {
    script: `const done=arguments[0]; (async()=>{const store=await import('/library-store.js');return ${expression}})().then(done,e=>done({error:e.message}))`,args:[],
  });
  const lesson='/lesson/mug/first-draft';
  await navigate(lesson);
  for (const close of ['button','escape']) {
    await press('Record drawing');
    await until(modal,'Capture did not open');
    if (close==='button') await press('Return to drawing');
    else await call('/actions','POST',{actions:[{type:'key',id:'esc',actions:[{type:'keyDown',value:'\uE00C'},{type:'keyUp',value:'\uE00C'}]}]});
    await until(async()=>!(await modal()),'Pristine capture did not close');
    assert.deepEqual(await read('await store.listDrafts()'),[]);
  }
  await press('Record drawing');await until(modal,'Capture did not open');
  await enterCaption('Private linocut study');await press('Save drawing');
  await until(async()=>(await body()).includes('View saved page'),'Missing receipt');
  await press('View saved page');
  await until(async()=>(await body()).includes('Compare with another drawing'),'Missing page actions');
  await press('Compare with another drawing');
  await until(async()=>(await body()).includes('Draw this study again'),'Missing single-page action');
  await press('Draw this study again');await until(async()=>js('return location.pathname.startsWith("/lesson/mug/")'),'Missing matching exercise');
  await press('Record drawing');await until(modal,'Capture did not reopen');
  await enterCaption('Draft remains private');await press('Return to drawing');
  await until(async()=>!(await modal()),'Draft not kept');
  await navigate('/sketchbook/backup');
  await until(async()=>(await body()).includes('Export completed drawings'),'Missing draft explanation');
  const snapshot=await read('await store.exportBook({completedOnly:true})');
  assert.equal(snapshot.pages.length,1);assert.equal(snapshot.pages[0].caption,'Private linocut study');
  await press('Export completed drawings');assert.equal((await read('await store.listDrafts()')).length,1);
  await press('Discard draft');await call('/alert/dismiss','POST',{});
  assert.equal((await read('await store.listDrafts()')).length,1);
  await navigate('/sketchbook?q=Private%20linocut');
  await until(()=>js('return !location.search.includes("Private")'),'Legacy private query retained');
  assert.equal(await js('return document.querySelector("input[type=search]").value'),'Private linocut');
  await js('document.querySelector(".book-card").click()');
  await until(async()=>(await body()).includes('Compare with another drawing'),'Page missing');
  assert.equal(await js('return location.href.includes("linocut")'),false);
  await call('/back','POST',{});
  await until(()=>js('return document.querySelector("input[type=search]")?.value==="Private linocut"'),'Back lost the filter');
}
