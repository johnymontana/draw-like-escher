// Real teaching routes against a controlled unavailable private adapter.
import assert from 'node:assert/strict';
import { withBrowser } from './browser-driver.mjs';

const site = process.env.STUDIO_TEST_URL || 'http://127.0.0.1:4173';
await withBrowser(site, async ({ call, js, until }) => {
  await call('/goog/cdp/execute', 'POST', { cmd: 'Page.addScriptToEvaluateOnNewDocument', params: { source: `
    Object.defineProperty(navigator,'locks',{value:undefined});
  ` } });
  await call('/url','POST',{url:site+'/lesson/mug/first-draft'});
  await until(()=>js('return !!document.querySelector(".storage-notice [role=status]")'),'Missing storage notice');
  assert.match(await js('return document.querySelector("main").innerText'), /Divide the page/);
  assert.ok(await js("return !!document.querySelector('a[href=\"/sketchbook/recovery\"]')"));
  const label=await js(`return [...document.querySelectorAll('button')].find(b=>b.textContent==='Record drawing')?.disabled`);
  assert.equal(label,true);
  assert.ok(await js(`return [...document.querySelectorAll('button')].some(b=>b.textContent==='Print exercise card')`));
});
console.log('Unsupported storage leaves lessons, printing, recovery and an explicit durable-save status.');
