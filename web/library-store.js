// Each visible save is the commit of a single IndexedDB transaction, including the
// original and its digest, the page metadata, and removal of the matching draft.
import { inspectPhoto, framedPhoto, validCorners } from './library-photo.js';
import { validateBookSettings } from './library-validation.js';

const stores = ['pages', 'originals', 'settings', 'drafts'];
const archiveType = 'drawing-studio.exchange';
const uuid = /^[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}$/i;
const slug = /^[a-z][a-z0-9]*(?:-[a-z0-9]+)*$/;
const sources = ['self-review', 'reader-test', 'geometric-check'];
const outcomes = ['unreviewed', 'observed', 'not-observed', 'uncertain'];
let connection;

function required(condition, message) {
  if (!condition) throw new Error(message);
}
function open() {
  if (connection) return connection;
  connection = new Promise((resolve, reject) => {
    const request = indexedDB.open('drawing-studio.sketchbook', 2);
    request.onupgradeneeded = () => {
      const db = request.result;
      for (const name of [...stores, 'state'])
        if (!db.objectStoreNames.contains(name)) db.createObjectStore(name);
    };
    request.onsuccess = () => {
      const db = request.result;
      db.onversionchange = () => {
        db.close();
        connection = undefined;
      };
      resolve(db);
    };
    request.onerror = () => {
      connection = undefined;
      reject(request.error);
    };
  });
  return connection;
}
function requestValue(request) {
  return new Promise((resolve, reject) => {
    request.onsuccess = () => resolve(request.result);
    request.onerror = () => reject(request.error);
  });
}
async function transaction(names, mode, action) {
  const db = await open();
  const tx = db.transaction(mode === 'readwrite' ? [...new Set([...names, 'state'])] : names, mode);
  const completed = new Promise((resolve, reject) => {
    tx.oncomplete = resolve;
    tx.onabort = () => reject(tx.error || new Error('The sketchbook operation was interrupted.'));
  });
  try {
    const result = await action((name) => tx.objectStore(name));
    if (mode === 'readwrite') {
      const state = tx.objectStore('state');
      state.put(((await requestValue(state.get('revision'))) || 0) + 1, 'revision');
    }
    await completed;
    return result;
  } catch (error) {
    try {
      tx.abort();
    } catch {
      /* Already complete or aborted. */
    }
    await completed.catch(() => {});
    if (error?.name === 'QuotaExceededError' || tx.error?.name === 'QuotaExceededError')
      throw new Error(
        'This browser has no more sketchbook space. Keep this window open, choose a smaller photo or free device storage, then retry.'
      );
    throw error;
  }
}
const read = (store, key) =>
  transaction([store], 'readonly', (s) => requestValue(s(store).get(key)));
const write = (store, key, value) =>
  transaction([store], 'readwrite', (s) => requestValue(s(store).put(value, key)));

export function nextPage(previous) {
  if (!/\d/.test(previous || '')) return '1';
  return (
    (previous || '')
      .trim()
      .replace(/\d+(?![\s\S]*\d)/, (n) => (BigInt(n) + 1n).toString().padStart(n.length, '0')) ||
    '1'
  );
}
export async function offeredPage() {
  const last = (await listPages()).find((p) => p.paper_page);
  return /\d/.test(last?.paper_page || '') ? nextPage(last.paper_page) : '1';
}
export const getPage = (id) => read('pages', id);
export const listPages = async () =>
  (await transaction(['pages'], 'readonly', (s) => requestValue(s('pages').getAll()))).sort(
    (a, b) => b.captured_at_ms - a.captured_at_ms || a.id.localeCompare(b.id)
  );
export async function getSetting(key, fallback = null) {
  return (await read('settings', key)) ?? fallback;
}
export const setSetting = (key, value) => write('settings', key, value);
export function updateSetting(key, fallback, change) {
  return transaction(['settings'], 'readwrite', async (s) => {
    const value = change((await requestValue(s('settings').get(key))) ?? fallback);
    await requestValue(s('settings').put(value, key));
    return value;
  });
}
export const getEdition = () => getSetting('edition', []);
export async function setEdition(ids) {
  return transaction(['settings', 'pages'], 'readwrite', async (s) => {
    required(Array.isArray(ids) && new Set(ids).size === ids.length, 'Choose each page once.');
    const keys = await Promise.all(ids.map((id) => requestValue(s('pages').getKey(id))));
    required(keys.every(Boolean), 'One of these drawings is no longer available.');
    await requestValue(s('settings').put(ids, 'edition'));
  });
}
export function editEdition(id, change) {
  return transaction(['settings', 'pages'], 'readwrite', async (s) => {
    required(await requestValue(s('pages').getKey(id)), 'This page is no longer available.');
    const ids = (await requestValue(s('settings').get('edition'))) || [];
    const at = ids.indexOf(id);
    if (change === 'add' && at < 0) ids.push(id);
    if (change === 'remove' && at >= 0) ids.splice(at, 1);
    if (typeof change === 'number' && at >= 0 && at + change >= 0 && at + change < ids.length) {
      [ids[at], ids[at + change]] = [ids[at + change], ids[at]];
    }
    await requestValue(s('settings').put(ids, 'edition'));
  });
}
export const getDraft = (key) => read('drafts', key);
const changedDraft =
  'This drawing changed in another tab. Close this form and reopen the current draft.';
export function putDraft(key, draft, expected = 0) {
  return transaction(['drafts', 'pages'], 'readwrite', async (store) => {
    const current = await requestValue(store('drafts').get(key));
    required(
      !(await requestValue(store('pages').getKey(draft.page.id))),
      'This drawing was already saved in another tab.'
    );
    required(
      (current?.edit_version || 0) === expected && (!current || current.page.id === draft.page.id),
      changedDraft
    );
    const edit_version = expected + 1;
    store('drafts').put({ ...draft, edit_version }, key);
    return edit_version;
  });
}
export function deleteDraft(key, expected) {
  return transaction(['drafts'], 'readwrite', async (store) => {
    const current = await requestValue(store('drafts').get(key));
    required(!current || expected === (current.edit_version || 0), changedDraft);
    store('drafts').delete(key);
  });
}
const emptyJudgment = () => ({ source: 'self-review', outcome: 'unreviewed', observation: '' });

export function newDrawing(lesson, exercise, page, id = crypto.randomUUID(), now = Date.now()) {
  const transfer = !exercise || exercise.id === lesson.transfer.id;
  const step = transfer ? lesson.transfer : exercise;
  const criterion = lesson.criteria.find((c) => c.id === step.criterion) || lesson.criteria[0];
  const topic = lesson.topic ?? (lesson.id.includes('-') ? lesson.id.split('-')[0] : null);
  return {
    id,
    captured_at_ms: now,
    lesson_id: lesson.id,
    version: lesson.version,
    exercise_id: step.id,
    criterion_id: criterion.id,
    criterion_prompt: criterion.prompt,
    skill_id: criterion.skill,
    mode: transfer ? 'independent' : 'guided',
    practice_only: !transfer && ['drill', 'worked-example', 'example'].includes(step.kind),
    caption: lesson.title,
    paper_page: page || null,
    project_id:
      topic === 'atlas'
        ? 'atlas-block'
        : ['escher', 'ui', 'maps', 'nature'].includes(topic)
          ? topic + '-project'
          : null,
    media: null,
    framing: null,
    judgment: emptyJudgment(),
    previous_answers: [],
  };
}
function validateJudgment(j) {
  required(
    j &&
      sources.includes(j.source) &&
      outcomes.includes(j.outcome) &&
      typeof j.observation === 'string',
    'The drawing has an invalid check.'
  );
  required(
    j.outcome !== 'observed' || j.observation.trim(),
    'Write what you observed on the page.'
  );
}
function validatePage(p) {
  required(
    p &&
      uuid.test(p.id) &&
      !/^0{8}-0{4}-0{4}-0{4}-0{12}$/.test(p.id) &&
      Number.isSafeInteger(p.captured_at_ms) &&
      p.captured_at_ms >= 0 &&
      Number.isSafeInteger(p.version) &&
      p.version > 0 &&
      [p.lesson_id, p.exercise_id, p.criterion_id, p.skill_id].every(
        (id) => typeof id === 'string' && slug.test(id)
      ) &&
      ['guided', 'independent'].includes(p.mode) &&
      typeof p.caption === 'string' &&
      typeof p.criterion_prompt === 'string' &&
      p.criterion_prompt.trim() &&
      (p.project_id == null || slug.test(p.project_id)) &&
      (p.paper_page == null || typeof p.paper_page === 'string') &&
      (p.practice_only == null || typeof p.practice_only === 'boolean'),
    'Invalid drawing in the sketchbook.'
  );
  validateJudgment(p.judgment);
  if (p.previous_answers != null) {
    required(Array.isArray(p.previous_answers), 'Invalid previous answers.');
    p.previous_answers.forEach(validateJudgment);
  }
  if (p.media) {
    const { digest, relative_path: path } = p.media;
    required(
      /^[a-f0-9]{64}$/.test(digest) &&
        [`media/${digest}.jpg`, `media/${digest}.png`].includes(path),
      'The photo record is invalid.'
    );
  }
  required(!p.framing || (p.media && validCorners(p.framing)), 'Invalid page corners.');
}
export async function sha(blob) {
  const hash = await crypto.subtle.digest('SHA-256', await blob.arrayBuffer());
  return Array.from(new Uint8Array(hash), (v) => v.toString(16).padStart(2, '0')).join('');
}
const canonical = (o) =>
  JSON.stringify(o, (_, value) =>
    value && typeof value === 'object' && !Array.isArray(value)
      ? Object.fromEntries(
          Object.keys(value)
            .sort()
            .map((k) => [k, value[k]])
        )
      : value
  );
export async function saveDrawing(draftKey, page, photo, expectedDraft) {
  const p = structuredClone(page);
  if (photo) {
    const { ext } = await inspectPhoto(photo);
    const digest = await sha(photo);
    p.media = { digest, relative_path: `media/${digest}.${ext}` };
  }
  validatePage(p);
  return transaction(['pages', 'originals', 'drafts'], 'readwrite', async (s) => {
    const previous = await requestValue(s('pages').get(p.id));
    const draft = draftKey != null ? await requestValue(s('drafts').get(draftKey)) : null;
    if (!previous && expectedDraft != null)
      required(draft?.page.id === p.id && draft.edit_version === expectedDraft, changedDraft);
    if (previous)
      required(
        canonical(previous) === canonical(p),
        'A different drawing already uses this save ID.'
      );
    else {
      if (p.media && !photo)
        required(
          await requestValue(s('originals').getKey(p.media.digest)),
          'The original photo is missing.'
        );
      if (photo) s('originals').put(photo, p.media.digest);
      s('pages').add(p, p.id);
    }
    if (draft?.page.id === p.id) s('drafts').delete(draftKey);
    return p;
  });
}
export async function answerCheck(id, expected, judgment) {
  validateJudgment(judgment);
  required(judgment.outcome !== 'unreviewed', 'Choose the result of your check.');
  return transaction(['pages'], 'readwrite', async (s) => {
    const p = await requestValue(s('pages').get(id));
    required(
      p &&
        canonical(expected) === canonical(p.judgment) &&
        ['uncertain', 'unreviewed'].includes(expected.outcome),
      'This check has changed. Reopen the drawing to see the current answer.'
    );
    required(canonical(expected) !== canonical(judgment), 'This answer has already been recorded.');
    if (expected.outcome !== 'unreviewed' || expected.observation)
      (p.previous_answers ||= []).push(expected);
    p.judgment = judgment;
    await requestValue(s('pages').put(p, id));
    return p;
  });
}
export async function getPhoto(page) {
  if (!page?.media) return null;
  const file = await read('originals', page.media.digest);
  required(file, 'The original photo is missing.');
  return page.framing ? framedPhoto(file, page.framing) : file;
}
export function isPracticeOnly(page, pack) {
  if (page.practice_only != null) return page.practice_only;
  if (
    pack.legacy_rehearsals?.some(
      (row) =>
        row.lesson === page.lesson_id &&
        row.versions.includes(page.version) &&
        row.exercises.includes(page.exercise_id)
    )
  )
    return true;
  const lesson = pack.lessons.find((l) => l.id === page.lesson_id && l.version === page.version);
  return (
    pack.format_version === 2 &&
    Boolean(
      lesson?.steps.some((s) => s.id === page.exercise_id && ['drill', 'example'].includes(s.kind))
    )
  );
}
export function evidence(pages, rehearsal = () => false) {
  const skills = new Map();
  for (const p of pages) {
    if (p.practice_only ?? rehearsal(p)) continue;
    const group = skills.get(p.skill_id) || {
      saved: [],
      practiced: [],
      independent: [],
      across: [],
      pending: [],
    };
    skills.set(p.skill_id, group);
    group.saved.push(p);
    if (p.mode === 'guided') group.practiced.push(p);
    if (p.mode === 'independent' && p.judgment.outcome === 'observed') group.independent.push(p);
    if (['uncertain', 'unreviewed'].includes(p.judgment.outcome)) group.pending.push(p);
  }
  for (const group of skills.values()) {
    const project = (p) => p.project_id || (p.lesson_id === 'atlas-block' ? p.lesson_id : null);
    const observed = group.saved.filter((p) => project(p) && p.judgment.outcome === 'observed');
    if (observed.some((p) => p.mode === 'independent') && new Set(observed.map(project)).size >= 2)
      group.across = observed;
  }
  return skills;
}
const toBase64 = (bytes) => {
  const parts = [];
  for (let off = 0; off < bytes.length; off += 24576)
    parts.push(btoa(String.fromCharCode(...bytes.subarray(off, off + 24576))));
  return parts.join('');
};
export async function exportBook({ completedOnly = false } = {}) {
  const snap = await transaction(stores, 'readonly', async (s) => {
    const [pages, keys, settings, photos, photoKeys, draftKeys] = await Promise.all([
      requestValue(s('pages').getAll()),
      requestValue(s('settings').getAllKeys()),
      requestValue(s('settings').getAll()),
      requestValue(s('originals').getAll()),
      requestValue(s('originals').getAllKeys()),
      requestValue(s('drafts').getAllKeys()),
    ]);
    required(completedOnly || !draftKeys.length, 'An unfinished drawing was added. Reopen Backup / restore to export completed drawings.');
    return {
      pages,
      settings: Object.fromEntries(keys.map((key, i) => [key, settings[i]])),
      photos,
      photoKeys,
    };
  });
  const media = {},
    requiredPhotos = new Set(snap.pages.filter((p) => p.media).map((p) => p.media.digest));
  required(
    requiredPhotos.size === snap.photoKeys.length &&
      snap.photoKeys.every((k) => requiredPhotos.has(k)),
    'The photo inventory is incomplete. Restore the missing original before making a backup.'
  );
  for (let i = 0; i < snap.photos.length; i++) {
    const photo = snap.photos[i],
      digest = snap.photoKeys[i];
    required(
      (await sha(photo)) === digest,
      'A stored photo failed its checksum. Restore a verified copy before making a backup.'
    );
    media[digest] = toBase64(new Uint8Array(await photo.arrayBuffer()));
  }
  validateBookSettings(snap.settings, snap.pages);
  return { format: archiveType, version: 1, pages: snap.pages, settings: snap.settings, media };
}
export async function inspectBook(file) {
  const revision = (await read('state', 'revision')) || 0;
  const book = JSON.parse(await file.text());
  required(
    book?.format === archiveType &&
      book.version === 1 &&
      Array.isArray(book.pages) &&
      book.media &&
      typeof book.media === 'object' &&
      !Array.isArray(book.media) &&
      book.settings &&
      typeof book.settings === 'object' &&
      !Array.isArray(book.settings),
    'Choose a Drawing Studio exchange (.studio.json) file.'
  );
  const ids = new Set(),
    originals = new Map();
  for (const p of book.pages) {
    validatePage(p);
    required(!ids.has(p.id), 'Duplicate page ID in archive.');
    ids.add(p.id);
  }
  validateBookSettings(book.settings, book.pages);
  const byDigest = new Map();
  for (const { media } of book.pages) {
    if (!media) continue;
    required(
      !byDigest.has(media.digest) || byDigest.get(media.digest) === media.relative_path,
      'A photo has conflicting formats.'
    );
    byDigest.set(media.digest, media.relative_path);
  }
  for (const [digest, data] of Object.entries(book.media)) {
    required(
      byDigest.has(digest) && typeof data === 'string' && data.length <= 180000000,
      'Invalid original photo entry.'
    );
    let bytes;
    if (Uint8Array.fromBase64) bytes = Uint8Array.fromBase64(data);
    else {
      const raw = atob(data);
      bytes = new Uint8Array(raw.length);
      for (let i = 0; i < raw.length; i++) bytes[i] = raw.charCodeAt(i);
    }
    const blob = new Blob([bytes], {
      type: byDigest.get(digest).endsWith('.jpg') ? 'image/jpeg' : 'image/png',
    });
    required((await sha(blob)) === digest, 'A photo checksum does not match its record.');
    const { ext } = await inspectPhoto(blob);
    required(byDigest.get(digest).endsWith('.' + ext), 'A photo format does not match its record.');
    originals.set(digest, blob);
  }
  required(originals.size === byDigest.size, 'The archive is missing a photo.');
  return { book, originals, revision };
}
export async function restoreBook(inspected) {
  return transaction(stores, 'readwrite', async (s) => {
    required(
      !(await requestValue(s('drafts').count())),
      'Finish or discard your drawing before restoring.'
    );
    required(
      ((await requestValue(s('state').get('revision'))) || 0) === inspected.revision,
      'The sketchbook changed while this backup was open. Select the backup again to review it.'
    );
    for (const name of stores) s(name).clear();
    for (const p of inspected.book.pages) s('pages').add(p, p.id);
    for (const [k, v] of Object.entries(inspected.book.settings)) s('settings').put(v, k);
    for (const [k, v] of inspected.originals) s('originals').add(v, k);
  });
}
export function listDrafts() {
  return transaction(['drafts'], 'readonly', async (s) => {
    const [keys, values] = await Promise.all([
      requestValue(s('drafts').getAllKeys()),
      requestValue(s('drafts').getAll()),
    ]);
    return keys.map((key, i) => [key, values[i]]);
  });
}
export function finishLearning(point, transferId, day, guided) {
  return transaction(['settings'], 'readwrite', async (s) => {
    const table = s('settings');
    table.put(point, 'resume');
    if (!guided) return;
    const [finishes, exercises, skipped, schedules] = await Promise.all(
      ['finishes', 'finishExercises', 'skippedReturns', 'returnSchedules'].map((k) =>
        requestValue(table.get(k))
      )
    );
    const dates = finishes || {},
      ids = exercises || {},
      skip = skipped || {},
      lesson = point.lesson_id;
    if (ids[lesson] !== transferId || dates[lesson] == null) {
      const others = (schedules || []).filter(
        (r) => r.lesson !== lesson || r.exercise !== ids[lesson]
      );
      if (ids[lesson] && dates[lesson] != null)
        others.push({
          lesson,
          exercise: ids[lesson],
          finished_day: dates[lesson],
          skipped_day: skip[lesson] ?? null,
        });
      const previous = others.find((r) => r.lesson === lesson && r.exercise === transferId);
      dates[lesson] = previous?.finished_day ?? day;
      ids[lesson] = transferId;
      delete skip[lesson];
      if (previous?.skipped_day != null) skip[lesson] = previous.skipped_day;
      table.put(others, 'returnSchedules');
      table.put(dates, 'finishes');
      table.put(ids, 'finishExercises');
      table.put(skip, 'skippedReturns');
    }
  });
}
