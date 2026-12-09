// A one-pixel synthetic PNG, with a distinct second byte sequence for the draft.
const png = Uint8Array.from(
  atob(
    'iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAwMCAO+ip1sAAAAASUVORK5CYII='
  ),
  (ch) => ch.charCodeAt(0)
);
const id = (n) => 'a5faa000-0000-4000-8000-' + String(n).padStart(12, '0');
const lesson = {
  id: 'mug',
  version: 3,
  title: 'Mug',
  topic: 'nature',
  criteria: [{ id: 'rim', skill: 'ellipse', prompt: 'Do the two sides of the rim meet?' }],
  transfer: { id: 'cup', criterion: 'rim' },
};
export async function populate(store, kind) {
  if (kind === 'empty') {
    await store.listPages();
    return;
  }
  if (kind === 'draft' || kind === 'large' || kind === 'mixed') {
    const parts = [png, new Uint8Array([1])];
    if (kind === 'large') parts.push(new Uint8Array(128 * 1024 * 1024 - png.length - 1));
    const draft = {
      page: store.newDrawing(lesson, null, 'A-09', id(999), 999),
      photo: new Blob(parts, { type: 'image/png' }),
    };
    draft.page.caption = 'Unfinished ellipse';
    await store.putDraft('mug/3/cup', draft, 0);
    draft.page.caption += ' study';
    await store.putDraft('mug/3/cup', draft, 1);
  }
  if (kind !== 'mixed') return;
  const original = new Blob([png], { type: 'image/png' });
  for (let n = 1; n <= 300; n++) {
    const page = store.newDrawing(
      lesson,
      n === 3 ? { id: 'connect', kind: 'example' } : null,
      String(n),
      id(n),
      n * 1000
    );
    if (n === 3) delete page.practice_only;
    if (n === 4) page.practice_only = true;
    if (n <= 2) {
      const margin = n / 10;
      page.framing = [
        [margin, margin],
        [1, margin],
        [1, 1],
        [margin, 1],
      ];
    }
    await store.saveDrawing(null, page, n <= 2 ? original : null);
    if (n === 1) {
      const uncertain = {
        source: 'self-review',
        outcome: 'uncertain',
        observation: 'Left edge unclear.',
      };
      await store.answerCheck(page.id, page.judgment, uncertain);
      await store.answerCheck(page.id, uncertain, {
        source: 'reader-test',
        outcome: 'observed',
        observation: 'Rim is continuous.',
      });
    }
  }
  await store.setEdition([id(9), id(1), id(2)]);
  await store.setSetting('web.presentation', { appearance: 'contrast', scale: 1.25 });
  await store.setSetting('future.record', { nested: [false, 0, null, 'É'] });
  await store.finishLearning(
    { lesson_id: 'mug', version: 3, exercise_id: 'cup' },
    'cup',
    100,
    true
  );
}
export async function sha(bytes) {
  const hash = await crypto.subtle.digest('SHA-256', bytes);
  return Array.from(new Uint8Array(hash), (b) => b.toString(16).padStart(2, '0')).join('');
}
export async function normalized(v) {
  if (v instanceof Blob)
    return { mime: v.type, length: v.size, sha256: await sha(await v.arrayBuffer()) };
  if (Array.isArray(v)) return Promise.all(v.map(normalized));
  if (v && typeof v === 'object') {
    return Object.fromEntries(
      await Promise.all(
        Object.keys(v)
          .sort()
          .map(async (k) => [k, await normalized(v[k])])
      )
    );
  }
  return v;
}
export async function manifest(entries) {
  const result = {};
  for (const [name, rows] of Object.entries(entries)) {
    const records = await normalized(rows);
    result[name] = {
      count: rows.length,
      sha256: await sha(new TextEncoder().encode(JSON.stringify(records))),
    };
  }
  return result;
}
export function differences(expected, actual, at = 'sketchbook') {
  if (Object.is(expected, actual)) return [];
  if (expected && actual && typeof expected === 'object' && typeof actual === 'object')
    return [...new Set([...Object.keys(expected), ...Object.keys(actual)])].flatMap((k) =>
      differences(expected[k], actual[k], at + '.' + k)
    );
  return [{ at, expected, actual }];
}
