// Drive ordinary learner controls in an isolated Chromium profile using the WebDriver protocol.
import { spawn } from 'node:child_process';
import { mkdtemp, rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { createServer } from 'node:net';
import { setTimeout as delay } from 'node:timers/promises';
import assert from 'node:assert/strict';

const site = process.env.STUDIO_TEST_URL || 'http://127.0.0.1:4173';
const profile = await mkdtemp(
  path.join(process.env.STUDIO_TEST_PROFILE_ROOT || tmpdir(), 'studio-web-test-')
);
const probe = createServer();
await new Promise((resolve) => probe.listen(0, '127.0.0.1', resolve));
const port = probe.address().port;
await new Promise((resolve) => probe.close(resolve));
const driver = spawn(process.env.CHROMEDRIVER || 'chromedriver', ['--port=' + port], {
  stdio: 'ignore',
});
let sid, driverError;
driver.on('error', (e) => {
  driverError = e;
});
async function api(endpoint, method = 'GET', data) {
  const http = await fetch('http://127.0.0.1:' + port + endpoint, {
    method,
    headers: { 'Content-Type': 'application/json' },
    body: data ? JSON.stringify(data) : undefined,
    signal: AbortSignal.timeout(20000),
  });
  const response = await http.json();
  if (!http.ok) throw Error(response.value?.message || 'WebDriver HTTP ' + http.status);
  return response.value;
}
const call = (endpoint, method, data) => api('/session/' + sid + endpoint, method, data);
const js = (script, ...args) => call('/execute/sync', 'POST', { script, args });
async function until(probe, message, timeout = 20000) {
  const start = Date.now();
  while (Date.now() - start < timeout) {
    if (driverError) throw driverError;
    if (await probe()) return;
    await delay(80);
  }
  let detail = '';
  if (sid)
    detail = await js(
      'return document.querySelector("dialog[open]")?.innerText||document.querySelector("main")?.innerText.slice(0,250)'
    ).catch(() => '');
  throw Error(message + ' ' + detail);
}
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
const cdp = (cmd, params = {}) => call('/goog/cdp/execute', 'POST', { cmd, params });
try {
  await until(
    () =>
      api('/status').then(
        () => true,
        () => false
      ),
    'Chromedriver did not start'
  );
  await until(
    () =>
      fetch(site).then(
        (r) => r.ok,
        () => false
      ),
    'The local studio is unavailable'
  );
  const options = {
    args: ['--headless', '--no-sandbox', '--disable-dev-shm-usage', '--user-data-dir=' + profile],
  };
  if (process.env.CHROME_BIN) options.binary = process.env.CHROME_BIN;
  sid = (
    await api('/session', 'POST', {
      capabilities: {
        alwaysMatch: {
          browserName: 'chrome',
          'goog:chromeOptions': options,
          'goog:loggingPrefs': { browser: 'ALL' },
        },
      },
    })
  ).sessionId;
  if (process.argv.includes('--exchange')) {
    const { checkExchange } = await import('./exchange-journey.mjs');
    await checkExchange({navigate,call});
  } else if (process.argv.includes('--sketchbook')) {
    const { checkSketchbookJourney } = await import('./sketchbook-journey.mjs');
    await checkSketchbookJourney({ navigate, js, press, until, body, call });
  } else {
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
      () => js('return location.pathname.includes("/sketchbook/page/")'),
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
  }
} finally {
  if (sid) await call('', 'DELETE').catch(() => {});
  driver.kill();
  await rm(profile, { recursive: true, force: true, maxRetries: 3, retryDelay: 100 });
}
