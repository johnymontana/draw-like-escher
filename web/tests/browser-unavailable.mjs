// Exercise public teaching and recovery with absent and expressly denied private storage.
import assert from 'node:assert/strict';
import { withBrowser } from './browser-driver.mjs';

const site = process.env.STUDIO_TEST_URL || 'http://127.0.0.1:4173';
await withBrowser(site, async ({ call, js, until }) => {
  for (const scenario of [
    { value: 'undefined', message: /cannot open a durable sketchbook/ },
    {
      value: "{request(){throw new DOMException('Synthetic permission denied','NotAllowedError')}}",
      message: /denied access/,
    },
  ]) {
    const { identifier } = await call('/goog/cdp/execute', 'POST', {
      cmd: 'Page.addScriptToEvaluateOnNewDocument',
      params: {
        source: "Object.defineProperty(navigator, 'locks', {value:" + scenario.value + '});',
      },
    });
    await call('/url', 'POST', { url: site + '/lesson/mug/first-draft' });
    await until(
      () => js('return !!document.querySelector(".storage-notice [role=status]")'),
      'Missing storage announcement'
    );
    assert.match(
      await js('return document.querySelector(".storage-notice [role=status]").textContent'),
      scenario.message
    );
    assert.match(await js('return document.querySelector("main").innerText'), /Divide the page/);
    assert.equal(
      await js(
        "return [...document.querySelectorAll('button')].find(b => b.textContent==='Record drawing')?.disabled"
      ),
      true
    );
    assert.ok(
      await js(
        "return [...document.querySelectorAll('button')].some(b => b.textContent==='Print exercise card' && !b.disabled)"
      )
    );

    const { nodes } = await call('/goog/cdp/execute', 'POST', {
      cmd: 'Accessibility.getFullAXTree',
      params: {},
    });
    assert.ok(
      nodes.some((n) => n.role.value === 'status' && !n.ignored),
      'Availability status missing from accessibility tree'
    );
    assert.ok(
      nodes.some(
        (n) => n.role.value === 'link' && n.name.value === 'Sketchbook recovery' && !n.ignored
      )
    );
    await js("document.querySelector('.storage-notice a').focus()");
    await call('/actions', 'POST', {
      actions: [
        {
          type: 'key',
          id: 'keyboard',
          actions: [
            { type: 'keyDown', value: '\uE007' },
            { type: 'keyUp', value: '\uE007' },
          ],
        },
      ],
    });
    await until(
      () => js('return document.querySelector("main h1")?.textContent === "Sketchbook recovery"'),
      'Keyboard recovery failed'
    );
    await call('/goog/cdp/execute', 'POST', {
      cmd: 'Page.removeScriptToEvaluateOnNewDocument',
      params: { identifier },
    });
  }
});
console.log(
  'Unsupported storage and permission denial have distinct accessible statuses, disabled saving, public print, and keyboard recovery.'
);
