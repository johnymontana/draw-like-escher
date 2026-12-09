import { spawn } from 'node:child_process';
import { mkdtemp, rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { createServer } from 'node:net';
import { setTimeout as delay } from 'node:timers/promises';

export async function withBrowser(site, check) {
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
    const startSession = async () => {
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
    };
    await startSession();
    const restart = async () => {
      await call('', 'DELETE');
      sid = undefined;
      await startSession();
    };

    const asyncJs = (script, ...args) => call('/execute/async', 'POST', { script, args });
    return await check({ call, js, asyncJs, until, restart });
  } finally {
    if (sid) await call('', 'DELETE').catch(() => {});
    driver.kill();
    await rm(profile, { recursive: true, force: true, maxRetries: 3, retryDelay: 100 });
  }
}
