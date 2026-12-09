// Run against a built distribution with a disposable test origin/profile.
import assert from 'node:assert/strict';
import { withBrowser } from './browser-driver.mjs';

const site = process.env.STUDIO_TEST_URL || 'http://127.0.0.1:4173';
const header = async (route, name) => (await fetch(site + route)).headers.get(name);
assert.doesNotMatch(await header('/', 'Content-Security-Policy'), /wasm-unsafe-eval/);
assert.match(await header('/storage-worker.js', 'Content-Security-Policy'), /'wasm-unsafe-eval'/);
assert.equal(await header('/relate/relate_bg.wasm', 'Content-Type'), 'application/wasm');

await withBrowser(site, async ({ call, asyncJs }) => {
  // A static public document doesn't start a service worker or the learner app.
  await call('/url', 'POST', { url: site + '/relate/LICENSE.txt' });
  const result = await asyncJs(`
    const done = arguments[arguments.length - 1];
    const worker = new Worker('/storage-worker.js', {type:'module'});
    worker.onerror = (e) => {worker.terminate(); done({error:e.message})};
    worker.onmessage = ({data}) => {worker.terminate(); done(data)};
    worker.postMessage({id:'test', command:'probe'});
  `);
  assert.equal(result.id, 'test');
  assert.equal(result.value, true, result.error);
});
console.log('Production-policy dedicated worker verified an OPFS write, close and reopen.');
