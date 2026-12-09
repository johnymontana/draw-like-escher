import assert from 'node:assert/strict';
import { withBrowser } from './browser-driver.mjs';

const browser = process.env.STUDIO_BROWSER || 'chrome';
const site = process.env.STUDIO_TEST_URL || 'http://127.0.0.1:4173';
const privateMode = process.env.STUDIO_PRIVATE === '1';
await withBrowser(
  site,
  async ({ call, js, asyncJs, until, restart, capabilities }) => {
    const go = (route) => call('/url', 'POST', { url: site + route });
    const run = async (code, ...args) => {
      const r = await asyncJs(
        `const done=arguments[arguments.length-1];(async()=>{${code}})().then(v=>done({v}),e=>done({error:e.message,code:e.code}));`,
        ...args
      );
      assert.ok(!r.error, JSON.stringify(r));
      return r.v;
    };
    const read = async (id) =>
      run(
        `const s=await import('/library-store.js');const p=await s.getPage(arguments[0]);return p?await s.sha(await s.getPhoto(p)):null;`,
        id
      );
    await go('/lesson/mug/first-draft');
    const probe = await run(`
      try {
        await (await import('/storage-broker.js')).probeStorage();
        return 'durable';
      } catch (error) {
        return error.code || 'unavailable';
      }`);
    if (!privateMode) {
      assert.equal(
        probe,
        'durable',
        browser + ' regular profile must support durable sketchbook storage'
      );
    }
    if (probe !== 'durable') {
      await until(
        () => js('return !!document.querySelector(".storage-notice [role=status]")'),
        'No storage announcement'
      );
      assert.ok(await js('return !!document.querySelector("main h1")'));
      await go('/sketchbook/recovery');
      await until(
        () => js('return document.querySelector("main h1")?.textContent==="Sketchbook recovery"'),
        'No recovery'
      );
      console.log(
        browser,
        capabilities.browserVersion,
        privateMode ? 'private' : 'normal',
        'recovery-only passed'
      );
      return;
    }
    const { id, digest } = await run(`const s=await import('/library-store.js');
    const unit=(await(await fetch('/data/course.json')).json()).lessons.find(l=>l.id==='mug');
    const canvas=document.createElement('canvas');canvas.width=16;canvas.height=21;canvas.getContext('2d').fillRect(0,0,11,12);
    const photo=await new Promise(ok=>canvas.toBlob(ok));
    const page=s.newDrawing(unit,unit.steps[0],'7');const saved=await s.saveDrawing(null,page,photo);
    return {id:saved.id,digest:await s.sha(photo)};`);
    const first = await call('/window');
    await js(
      "window.open(arguments[0], '_blank');return true",
      site + '/sketchbook/page#drawing=' + id
    );
    await until(
      async () => (await call('/window/handles')).length === 2,
      'A second sketchbook tab did not open'
    );
    const handle = (await call('/window/handles')).find((id) => id !== first);
    await call('/window', 'POST', { handle });
    await go('/sketchbook/page#drawing=' + id);
    assert.equal(await read(id), digest);
    await call('/window', 'POST', { handle: first });
    await call('/window', 'DELETE');
    await call('/window', 'POST', { handle });
    assert.equal(await read(id), digest);
    await restart();
    await go('/sketchbook');
    const reopened = await read(id);
    if (privateMode) assert.equal(reopened, null);
    else assert.equal(reopened, digest);
    console.log(
      browser,
      capabilities.browserVersion,
      privateMode ? 'private — cleared on exit' : 'normal — retained after cold restart',
      'photo hash, tab takeover, restart passed'
    );
  },
  { browser, privateMode }
);
