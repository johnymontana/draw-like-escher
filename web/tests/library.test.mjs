import assert from 'node:assert/strict';
import { test } from 'node:test';
import { nextPage, evidence, newDrawing, isPracticeOnly } from '../library-store.js';
import { validCorners } from '../library-photo.js';
const lesson = {
  id: 'sample',
  version: 1,
  topic: 'nature',
  title: 'Sample',
  criteria: [{ id: 'rim', prompt: 'Can you see the rim?', skill: 'ellipse' }],
  transfer: { id: 'cup', criterion: 'rim' },
};
const draw = (kind, mode, project, observed = true) => {
  const a = newDrawing(
    lesson,
    mode === 'guided' ? { id: 'mark', kind } : null,
    '4',
    'd2585f1d-6133-45fe-8e32-e27df79cd399',
    5
  );
  return {
    ...a,
    project_id: project,
    judgment: {
      source: 'self-review',
      outcome: observed ? 'observed' : 'uncertain',
      observation: 'The top rim is narrower.',
    },
  };
};
test('the native sketchbook numbering keeps width, suffixes and long page numbers', () => {
  for (const [prev, next] of [
    ['Book 2 p. 09 left', 'Book 2 p. 10 left'],
    ['back cover', '1'],
    [null, '1'],
    ['9'.repeat(33), '1' + '0'.repeat(33)],
  ])
    assert.equal(nextPage(prev), next);
});
test('practice drawings preserve their checks but never contribute skill evidence', () => {
  const rows = [
    draw('drill', 'guided', 'nature-project'),
    draw('example', 'guided', 'maps-project'),
    draw('practice', 'guided', 'nature-project'),
    draw(null, 'independent', 'maps-project'),
    draw(null, 'independent', 'atlas-block', false),
  ];
  const g = evidence(rows).get('ellipse');
  assert.equal(g.saved.length, 3);
  assert.equal(g.practiced.length, 1);
  assert.equal(g.independent.length, 1);
  assert.equal(g.pending.length, 1);
  assert.equal(g.across.length, 2);
});
test('framing requires an ordered convex quadrilateral occupying enough of the original', () => {
  assert(
    validCorners([
      [0, 0],
      [1, 0],
      [1, 1],
      [0, 1],
    ])
  );
  for (const p of [
    new Array(4),
    [
      [0, 0],
      [1, 1],
      [0, 1],
      [1, 0],
    ],
    [
      [0, 0],
      [0.001, 0],
      [0.001, 0.001],
      [0, 0.001],
    ],
    [
      [0, 0],
      [2, 0],
      [1, 1],
      [0, 1],
    ],
  ])
    assert(!validCorners(p));
});

test('legacy studio examples use the version in which the drawing was captured', async () => {
  const { readFile } = await import('node:fs/promises');
  const legacy_rehearsals = JSON.parse(
    await readFile(new URL('../../content/schema/legacy-rehearsals.json', import.meta.url))
  );
  const pack = {
    format_version: 2,
    legacy_rehearsals,
    lessons: [{ id: 'mug', version: 7, steps: [{ id: 'connect', kind: 'example' }] }],
  };
  const saved = { lesson_id: 'mug', exercise_id: 'connect', version: 1 };
  assert.equal(isPracticeOnly(saved, pack), false);
  assert.equal(isPracticeOnly({ ...saved, version: 3 }, pack), true);
  assert.equal(isPracticeOnly({ ...saved, version: 7 }, pack), true);
  assert.equal(isPracticeOnly({ ...saved, version: 3, practice_only: false }, pack), false);
});

test('archive preflight requires valid drawing links before replacing a sketchbook', async () => {
  const { validateBookSettings } = await import('../library-validation.js');
  const a = draw('practice', 'guided', 'nature-project'),
    b = { ...a, id: '8e3bfbdb-758f-4d18-bcde-91cb4ad609db' };
  const settings = {
    edition: [a.id, b.id],
    readerNotes: { [a.id]: ['Reader saw the opening.'] },
    'web.presentation': { appearance: 'contrast', scale: 2 },
  };
  validateBookSettings(settings, [a, b]);
  for (const bad of [
    { edition: [a.id, a.id] },
    { readerNotes: { ghost: ['orphan'] } },
    { coachReviews: [{}] },
    { revisionNotes: [{}] },
    { flows: [[a.id, b.id]] },
    { resume: { lesson_id: 'ghost' } },
    { finishes: { mug: 1 } },
    { reviewExchange: { page: {} } },
    { 'web.presentation': { scale: 0 } },
  ]) {
    assert.throws(() => validateBookSettings({ ...settings, ...bad }, [a, b]), /invalid/);
  }
});
