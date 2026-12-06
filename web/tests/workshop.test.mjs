import test from 'node:test';
import assert from 'node:assert/strict';
import { studyContext } from '../workshop-dom.js';
import {
  crossings,
  dist,
  measure,
  slopeSummary,
  snap,
  tileCopy,
  tileExample,
  tileSeams,
} from '../workshop-geometry.js';

test('the paper survey and steepness reverse with path direction', () => {
  const a = [90, 218],
    b = [690, 218],
    pts = crossings(a, b);
  assert.deepEqual(
    pts.map((p) => p.h),
    [100, 110, 120, 130, 140, 145, 140, 130, 120, 110, 100]
  );
  assert.deepEqual(
    pts.map((p) => Math.round(p.site[0])),
    [110, 230, 350, 440, 495, 515, 535, 560, 590, 630, 670]
  );
  assert.match(slopeSummary(pts), /end flank is steeper/);
  assert.match(slopeSummary(crossings(b, a)), /start flank is steeper/);
  assert.equal(crossings([0, 94], [800, 94]).length, 1);
  assert.equal(crossings([200, 210], [200, 210]).length, 0);
  assert.equal(crossings([5, 3], [7, 11]).length, 0);
});
test('tile edges use exact lattice segments and quarter turns about the pivot', () => {
  assert.deepEqual(tileSeams(tileExample), []);
  assert.ok(tileSeams(tileExample, true).length > 0);
  assert.equal(
    tileSeams([
      [0, 0],
      [8, 8],
      [0, 8],
      [8, 0],
    ]),
    null
  );
  assert.equal(
    tileSeams([
      [0, 0],
      [1, 1],
    ]),
    null
  );
  assert.deepEqual(
    tileSeams(
      [
        [0, 0],
        [8, 0],
        [8, 8],
        [0, 8],
        [0, 4],
      ],
      true
    ),
    []
  );
  assert.deepEqual(tileCopy([[4, 4]], -1, 0, true), [[-4, 4]]);
});
test('measure original-image units, plumb and prediction geometry', () => {
  assert.deepEqual(
    measure([
      [10, 10],
      [10, 15],
      [20, 10],
    ]),
    { ratio: 2, angle: 90, plumb: 0 }
  );
  assert.equal(
    measure([
      [0, 0],
      [1, 0],
      [1, 0],
    ]),
    null
  );
  assert.deepEqual(
    snap(
      [11, 17],
      [
        [10, 90],
        [3, 16],
      ],
      1
    ),
    [10, 16]
  );
  assert.equal(dist([0, 0], [3, 4]), 5);
});

test('saved and independent exercises keep their original reference and criterion', () => {
  const lesson = {
    id: 'mug',
    steps: [{ id: 'look' }],
    transfer: { id: 'draw' },
    criteria: [{ id: 'shape', skill: 'negative-space', prompt: 'Trace the edge.' }],
  };
  const pack = { lessons: [lesson] };
  const page = {
    lesson_id: 'mug',
    exercise_id: 'draw',
    criterion_id: 'shape',
    skill_id: 'negative-space',
    criterion_prompt: 'Trace the edge.',
  };
  const query = new URLSearchParams({ lesson: 'mug', step: 'draw' });
  assert.equal(studyContext(pack, query).step, lesson.transfer);
  assert.equal(studyContext(pack, query, page).current, true);
  assert.equal(
    studyContext(pack, query, { ...page, criterion_prompt: 'An older check' }).current,
    false
  );
  assert.equal(studyContext(pack, query, { ...page, lesson_id: 'retired' }).lesson, undefined);
});
