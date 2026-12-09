// Drive ordinary learner controls in an isolated Chromium profile.
import assert from 'node:assert/strict';
import { withBrowser } from './browser-driver.mjs';

const site = process.env.STUDIO_TEST_URL || 'http://127.0.0.1:4173';
await withBrowser(site, async ({ call, js, until }) => {
  async function navigate(route) {
    console.log('Visit ' + route);
    await call('/url', 'POST', { url: site + route });
    await until(
      () =>
        js(
          'return !document.querySelector("main")?.hasAttribute("aria-busy") && !!document.querySelector("main h1")'
        ),
      'No rendered heading at ' + route
    );
  }
  async function press(text) {
    const id = await js(
      'return [...document.querySelectorAll("button,a")].find(n=>n.getClientRects().length && n.textContent.trim()===arguments[0])',
      text
    );
    assert.ok(id, 'Missing control ' + text);
    console.log('Activate ' + text);
    await call('/element/' + Object.values(id)[0] + '/click', 'POST', {});
  }
  const body = () => js('return document.querySelector("main").innerText');
  if (process.argv.includes('--exchange')) {
    const { checkExchange } = await import('./exchange-journey.mjs');
    await checkExchange({navigate,call});
    return;
  }
  if (process.argv.includes('--sketchbook')) {
    const { checkSketchbookJourney } = await import('./sketchbook-journey.mjs');
    await checkSketchbookJourney({ navigate, js, press, until, body, call });
    return;
  }
  const cdp = (cmd, params = {}) => call('/goog/cdp/execute', 'POST', { cmd, params });
  await navigate('/');
  assert.match(await body(), /Divide the page/);
  await press('Record drawing');
  await until(
    () => js('return !!document.querySelector("dialog.book-capture[open]")'),
    'Record form failed to open'
  );
  await press('Save drawing');
  await until(async () => (await body()).includes('View saved page'), 'No save receipt');
  await press('View saved page');
  await until(
    () => js('return location.pathname === "/sketchbook/page" && location.hash.includes("drawing=")'),
    'Saved sheet was not opened'
  );
  await navigate('/');
  assert.match(await body(), /Your desk/i);
  await navigate('/lesson/mug/see-table');
  await until(
    () => js('return !!navigator.serviceWorker.controller'),
    'Service worker did not activate'
  );
  await press('Menu');
  await press('Offline course');
  await until(
    () =>
      js(
        'return document.querySelector("dialog[open]").innerText.includes("Download full course")'
      ),
    'Offline menu unavailable'
  );
  await press('Download full course');
  await until(async () => {
    const t = await js('return document.querySelector("dialog[open]").innerText');
    if (t.includes('try again.')) throw Error(t);
    return !t.includes('Checking course availability');
  }, 'Download status missing');
  await until(
    () =>
      js(
        'return document.querySelector("dialog[open]").innerText.includes("full course is available offline")'
      ),
    'Offline course failed to install',
    120000
  );
  await press('Close');
  await cdp('Network.enable');
  await cdp('Network.emulateNetworkConditions', {
    offline: true,
    latency: 0,
    downloadThroughput: 0,
    uploadThroughput: 0,
  });
  await navigate('/lesson/mug/see-table');
  assert.match(await body(), /handle/i);
  await navigate('/bench/terrain');
  assert.match(await body(), /Terrain profile/);
  await navigate('/sketchbook');
  assert.match(await body(), /1/);
  const errors = (await call('/log', 'POST', { type: 'browser' })).filter(
    (row) => row.level === 'SEVERE'
  );
  assert.deepEqual(
    errors.map((e) => e.message),
    []
  );
  console.log(
    'Passed paper capture, page inspection, reopen, course download and offline deep links.'
  );
});
