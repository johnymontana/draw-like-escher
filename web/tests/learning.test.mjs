import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import {
  nextStudy,
  ordered,
  oriented,
  localDay,
  lessonPath,
  pinupSuggestions,
  practiceChoices,
  shortExercise,
  timedPractice,
} from '../lesson-ui.js';
const root = new URL('../../content/studio/', import.meta.url);
const manifest = JSON.parse(await readFile(new URL('pack.json', root)));
const lessons = await Promise.all(
  manifest.lessons.map(async (file) => ({
    ...JSON.parse(await readFile(new URL(file, root))),
    base: new URL('./', new URL(file, root)).href,
  }))
);
const pack = { ...manifest, lessons };
test('next guided study follows the native catalog readiness and taught order', () => {
  assert.equal(nextStudy(pack, {}).id, 'mug');
  assert.equal(nextStudy(pack, { mug: 738000 }).id, 'line-weight-warmup');
  const finished = {};
  let next;
  while ((next = nextStudy(pack, finished))) {
    assert.ok(next.prerequisites.every((id) => finished[id] !== undefined));
    finished[next.id] = 0;
  }
  assert.equal(Object.keys(finished).length, lessons.length);
  assert.equal(ordered(pack).length, 38);
});
test('every exercise deep link selects one stable authored ID, including transfers', () => {
  let steps = 0;
  for (const l of lessons) {
    const ids = new Set(l.steps.map((s) => s.id));
    assert.ok(!ids.has(l.transfer.id));
    assert.equal(ids.size, l.steps.length);
    steps += ids.size;
    for (const s of [...l.steps, l.transfer])
      assert.equal(lessonPath(l, s), '/lesson/' + l.id + '/' + s.id);
  }
  assert.equal(steps, 251);
});
test('only authored handedness substitutions change the prompt', () => {
  const unit = lessons.find((l) => l.left_hand_text && Object.keys(l.left_hand_text).length);
  const [right, left] = Object.entries(unit.left_hand_text)[0];
  assert.equal(oriented(unit, right, true), left);
  assert.equal(oriented(unit, right, false), right);
  assert.equal(oriented(unit, 'Plain label', true), 'Plain label');
});
test('return practice records use local calendar dates matching native archives', () => {
  assert.equal(localDay(new Date(1970, 0, 1, 12).valueOf()), 719163);
  assert.equal(
    localDay(new Date(2026, 11, 6, 23, 59).valueOf()),
    localDay(new Date(2026, 11, 6, 0, 1).valueOf())
  );
});

test('pin-up alternatives are ready, unique and fall back to other studies for terminal lessons', () => {
  const done = Object.fromEntries(pack.lessons.map((l) => [l.id, 1]));
  for (const unit of [pack.lessons[0], pack.lessons.at(-1)]) {
    const cards = pinupSuggestions(pack, unit, done);
    assert.equal(cards.length, unit.id === 'mug' ? 4 : 3);
    assert.equal(new Set(cards.map((c) => c.unit)).size, cards.length);
    assert.ok(cards.every((c) => c.unit !== unit));
  }
  for (const card of pinupSuggestions(pack, pack.lessons[0], {}))
    assert.equal(card.unit.prerequisites.length, 0);
});
test('desk practice selects a checked exercise preceded by its nearest drill and excludes rehearsal evidence', () => {
  const unit = {
    id: 'prep',
    criteria: [{ id: 'check', skill: 'edges' }],
    steps: [
      { id: 'a', kind: 'practice' },
      { id: 'b', kind: 'drill' },
      { id: 'c', kind: 'example' },
      { id: 'd', kind: 'practice', criterion: 'check' },
    ],
  };
  const project = { id: 'nature-project', prerequisites: ['prep'] },
    course = { lessons: [unit, project] };
  const page = {
    id: 'page',
    lesson_id: 'old',
    project_id: 'other',
    skill_id: 'edges',
    judgment: { outcome: 'observed' },
    captured_at_ms: 100,
  };
  assert.equal(shortExercise(unit, 'edges').id, 'b');
  assert.deepEqual(
    practiceChoices(
      course,
      [{ ...page, project_id: project.id }, { ...page, practice_only: true }, page],
      (p) => p.practice_only
    ),
    [{ unit, project, page, skill: 'edges' }]
  );
});

test('catalog times sum guided steps, prefer authored minutes and retain legacy timed prompts', () => {
  const step = (prompt, minutes) => ({prompt, minutes});
  assert.equal(timedPractice({
    steps: [step('1 hour · Draw.', 1), step('30 seconds · Look.'), step('Observe the second edge.')],
    transfer: step('Independent observation.', 10),
  }), '1 minute 30 seconds of timed practice');
  assert.equal(timedPractice({steps: [step('Draw the third pane.')]}), '');
});
