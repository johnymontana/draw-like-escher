import { validateWorkshopRecords } from './workshop-records.js';
// Validate relationships before replacing a complete sketchbook.
const record = (v) => v !== null && typeof v === 'object' && !Array.isArray(v);
const text = (v) => typeof v === 'string' && v.trim().length > 0;
const slug = (v) => typeof v === 'string' && /^[a-z][a-z0-9]*(?:-[a-z0-9]+)*$/.test(v);
const hash = (v) => typeof v === 'string' && /^[a-f0-9]{64}$/.test(v);
const uuid = (v) =>
  typeof v === 'string' &&
  /^[a-f0-9]{8}(?:-[a-f0-9]{4}){3}-[a-f0-9]{12}$/i.test(v) &&
  /[1-9a-f]/i.test(v);
const day = (v) => Number.isInteger(v) && v >= -2147483648 && v <= 2147483647;
const unique = (a) => Array.isArray(a) && new Set(a).size === a.length;
function ensure(ok, key) {
  if (!ok) throw Error('The sketchbook has invalid ' + key + '.');
}
export function validateBookSettings(settings, pages) {
  validateWorkshopRecords(settings, pages);
  const byId = new Map(pages.map((p) => [p.id, p]));
  const known = (a) => unique(a) && a.every((id) => byId.has(id));
  const field = (key, fallback, test) => {
    const val = Object.hasOwn(settings, key) ? settings[key] : fallback;
    ensure(test(val), key);
    return val;
  };
  const map = (key, keyTest, valTest) =>
    field(
      key,
      {},
      (m) => record(m) && Object.entries(m).every(([k, v]) => keyTest(k) && valTest(v))
    );
  const rows = (key, check) => field(key, [], (a) => Array.isArray(a) && a.every(check));
  field('edition', [], known);
  const flows = rows('flows', (a) => known(a) && a.length >= 3 && a.length <= 4);
  ensure(unique(flows.map((a) => a[0])), 'paper screen orders');
  map(
    'readerNotes',
    (id) => byId.has(id),
    (a) => unique(a) && a.every(text)
  );
  map('projectSkills', slug, (a) => unique(a) && a.every(slug));
  const finish = map('finishes', slug, day),
    exercises = map('finishExercises', slug, slug);
  ensure(
    Object.keys(finish).every((k) => Object.hasOwn(exercises, k)) &&
      Object.keys(exercises).every((k) => Object.hasOwn(finish, k)),
    'guided finishes'
  );
  map('skippedReturns', (id) => Object.hasOwn(finish, id), day);
  const schedules = rows(
    'returnSchedules',
    (r) =>
      record(r) &&
      slug(r.lesson) &&
      slug(r.exercise) &&
      day(r.finished_day) &&
      (r.skipped_day == null || day(r.skipped_day))
  );
  ensure(unique(schedules.map((r) => r.lesson + '/' + r.exercise)), 'return schedules');
  field(
    'resume',
    null,
    (r) =>
      r == null ||
      (record(r) &&
        slug(r.lesson_id) &&
        slug(r.exercise_id) &&
        Number.isInteger(r.version) &&
        r.version > 0 &&
        (r.pinup_for == null || slug(r.pinup_for)) &&
        (r.repetitions_done == null ||
          (Number.isInteger(r.repetitions_done) && r.repetitions_done >= 0)))
  );
  const kept = rows('coachReviews', (r) => {
    const p = byId.get(r?.attempt);
    return (
      p &&
      uuid(r.id) &&
      r.lesson === p.lesson_id &&
      r.version === p.version &&
      r.criterion === p.criterion_id &&
      [r.model, r.observation, r.experiment, r.check].every(text) &&
      typeof r.intent === 'string' &&
      typeof r.matching_reference === 'boolean' &&
      hash(r.weights_hash) &&
      hash(r.projector_hash)
    );
  });
  const reviews = new Map(kept.map((r) => [r.id, r]));
  ensure(reviews.size === kept.length, 'review identifiers');
  const revisions = map('coachRevisions', (id) => reviews.has(id), known);
  for (const [id, ids] of Object.entries(revisions)) {
    const p = byId.get(reviews.get(id).attempt);
    ensure(
      ids.every((id) => {
        const v = byId.get(id);
        return (
          p.id !== id &&
          p.captured_at_ms <= v.captured_at_ms &&
          ['lesson_id', 'skill_id', 'criterion_id', 'criterion_prompt'].every(
            (key) => p[key] === v[key]
          )
        );
      }),
      'review revision pages'
    );
  }
  const comparisons = rows('revisionNotes', (n) => {
    const a = byId.get(n?.earlier),
      b = byId.get(n?.later);
    return (
      a &&
      b &&
      a.id !== b.id &&
      a.captured_at_ms <= b.captured_at_ms &&
      a.skill_id === b.skill_id &&
      n.skill === b.skill_id &&
      n.criterion_key === [b.lesson_id, b.version, b.criterion_id].join('/') &&
      uuid(n.id) &&
      text(n.reflection) &&
      text(n.comparison) &&
      (n.model == null
        ? n.model_artifacts == null
        : text(n.model) &&
          Array.isArray(n.model_artifacts) &&
          n.model_artifacts.length === 2 &&
          n.model_artifacts.every(hash))
    );
  });
  ensure(unique(comparisons.map((n) => n.id)), 'comparison identifiers');
  const observations = rows('comparisons', (n) => {
    const a = byId.get(n?.earlier),
      b = byId.get(n?.later);
    if (
      !a ||
      !b ||
      a.id === b.id ||
      !uuid(n.id) ||
      !text(n.reflection) ||
      !text(n.comparison) ||
      typeof n.starter !== 'string' ||
      !['general', 'criterion'].includes(n.kind)
    )
      return false;
    if (
      n.kind === 'criterion'
        ? a.skill_id !== b.skill_id ||
          a.practice_only ||
          b.practice_only ||
          n.criterion_key !== [b.lesson_id, b.version, b.criterion_id].join('/')
        : n.criterion_key != null
    )
      return false;
    const marker = n.marker;
    return (
      marker == null ||
      (marker.page === b.id &&
        typeof marker.image === 'string' &&
        [marker.x, marker.y].every((v) => Number.isFinite(v) && v >= 0 && v <= 1))
    );
  });
  ensure(unique(observations.map((n) => n.id)), 'comparison observation IDs');
  map(
    'reviewExchange',
    (key) => text(key),
    (packet) => {
      if (
        !record(packet) ||
        !uuid(packet.id) ||
        typeof packet.intent !== 'string' ||
        typeof packet.reference !== 'boolean'
      )
        return false;
      const r = packet.response;
      if (r == null) return true;
      if (r.kind === 'feedback')
        return (
          text(r.model) &&
          hash(r.weights_hash) &&
          hash(r.projector_hash) &&
          record(r.advice) &&
          [r.advice.observation, r.advice.experiment, r.advice.check].every(text)
        );
      return ['authored', 'clearer'].includes(r.kind) && text(r.message);
    }
  );
  const prefs = settings['web.presentation'];
  if (prefs != null) {
    ensure(
      record(prefs) &&
        (!Object.hasOwn(prefs, 'scale') ||
          (Number.isFinite(prefs.scale) && prefs.scale >= 0.75 && prefs.scale <= 2)) &&
        (!Object.hasOwn(prefs, 'appearance') ||
          ['daylight', 'dim', 'contrast', 'system'].includes(prefs.appearance)) &&
        (prefs.bindings == null ||
          (record(prefs.bindings) &&
            Object.values(prefs.bindings).every((v) => typeof v === 'string'))),
      'display settings'
    );
  }
}
