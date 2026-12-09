// Synthetic records for measuring the same public storage API in both release bundles.
const lesson = {
  id: 'mug',
  version: 3,
  title: 'Mug',
  topic: 'nature',
  criteria: [
    {
      id: 'rim',
      skill: 'ellipse',
      prompt: 'Do the two sides of the rim meet?',
    },
  ],
  transfer: { id: 'cup', criterion: 'rim' },
};
const id = (n) => 'a5faa000-0000-4000-8000-' + String(n).padStart(12, '0');
async function photo(n, size) {
  const canvas = document.createElement('canvas');
  canvas.width = 320;
  canvas.height = 240;
  const ctx = canvas.getContext('2d');
  ctx.fillStyle = 'white';
  ctx.fillRect(0, 0, 320, 240);
  ctx.fillStyle = '#4b4a49';
  ctx.fillRect(n, 8, 3, 220);
  const image = await new Promise((resolve) => canvas.toBlob(resolve, 'image/png'));
  return new Blob([image, new Uint8Array(size - image.size)], {
    type: 'image/png',
  });
}
export async function seed(s, kind) {
  if (kind === 'mixed') return (await import('./fixtures.js')).populate(s, kind);
  for (let n = 1; n <= 300; n++) {
    const p = s.newDrawing(lesson, null, String(n), id(n), n * 1000);
    await s.saveDrawing(null, p, n <= 48 ? await photo(n, 512 * 1024) : null);
  }
}
const elapsed = async (fn) => {
  const start = performance.now();
  const result = await fn();
  return [performance.now() - start, result];
};
export async function warm(s) {
  const times = { list: [], search: [], save: [] };
  let worstFrame = 0,
    previous,
    frames = 0,
    handle;
  function frame(t) {
    if (previous !== undefined) worstFrame = Math.max(worstFrame, t - previous);
    previous = t;
    frames++;
    handle = requestAnimationFrame(frame);
  }
  handle = requestAnimationFrame(frame);
  try {
    for (let n = 0; n < 30; n++) {
      const [list, pages] = await elapsed(() => s.listPages());
      if (pages.length !== 300) throw Error('The list benchmark requires exactly 300 pages.');
      times.list.push(list);
      const [search, matches] = await elapsed(async () =>
        (await s.listPages()).filter((p) =>
          [p.caption, p.paper_page, p.lesson_id].some((v) =>
            v?.toLowerCase().includes(String(10 + n))
          )
        )
      );
      if (!matches.length) throw Error('Invalid search result');
      times.search.push(search);
    }
    for (let n = 0; n < 30; n++) {
      const p = s.newDrawing(lesson, null, 'Pencil ' + n);
      times.save.push((await elapsed(() => s.saveDrawing(null, p, null)))[0]);
    }
    await new Promise((resolve) => requestAnimationFrame(resolve));
  } finally {
    cancelAnimationFrame(handle);
  }
  return { ...times, worstFrame, frames };
}
export async function restore(s, kind) {
  if (kind === 'mixed') await s.deleteDraft('mug/3/cup', 2);
  const [exportMs, book] = await elapsed(() => s.exportBook());
  const archive = new Blob([JSON.stringify(book)]);
  const [restoreMs] = await elapsed(async () => s.restoreBook(await s.inspectBook(archive)));
  if ((await s.listPages()).length !== 330) throw Error('Restore lost a page');
  return { exportMs, restoreMs, archiveBytes: archive.size };
}
export async function large(s) {
  const image = await photo(83, 128 * 1024 * 1024 - 1);
  const p = s.newDrawing(lesson, null, 'Large photo');
  const [ms, result] = await elapsed(async () => {
    try {
      const saved = await s.saveDrawing(null, p, image);
      const blob = await s.getPhoto(saved);
      if (blob.size !== image.size || (await s.sha(blob)) !== saved.media.digest)
        throw Error('Large original bytes changed');
      return 'saved and verified';
    } catch (e) {
      if (!/quota|space|storage is full/i.test(e.message)) throw e;
      if (await s.getPage(p.id)) throw Error('Partial large-photo save after quota error');
      const fallback = s.newDrawing(lesson, null, 'Recovery');
      await s.saveDrawing(null, fallback, null);
      return 'recoverable quota; subsequent paper save succeeded';
    }
  });
  return { bytes: image.size, ms, result };
}
