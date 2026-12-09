// This bridge is only for recognizing, fencing and recovering an existing sketchbook.
const databaseName = 'drawing-studio.sketchbook';
export const legacyTables = ['pages', 'originals', 'settings', 'drafts', 'state'];
export const legacyFenceVersion = 3;
const request = r => new Promise((ok, no) => {
  r.onsuccess = () => ok(r.result);
  r.onerror = () => no(r.error);
});

export async function openLegacy() {
  const r = indexedDB.open(databaseName);
  let absent = false;
  r.onupgradeneeded = () => {
    // A versionless open of a missing database starts an upgrade. Aborting leaves no DB.
    absent = true;
    r.transaction.abort();
  };
  let db;
  try { db = await request(r); }
  catch (e) { if (absent && e.name === 'AbortError') return null; throw e; }
  db.onversionchange = () => db.close();
  if (db.version > legacyFenceVersion) {
    db.close();
    throw Error('A newer studio owns this sketchbook. Open it with that version to recover your work.');
  }
  const names = [...db.objectStoreNames];
  const expected = db.version === 1 ? legacyTables.slice(0,4) : legacyTables;
  if (names.some(name => !legacyTables.includes(name)) ||
      (db.version !== legacyFenceVersion && expected.some(name => !names.includes(name)))) {
    db.close();
    throw Error('Unrecognized legacy sketchbook layout. Its records have been preserved.');
  }
  if (db.version === legacyFenceVersion && names.length &&
      legacyTables.slice(0,4).some(name => !names.includes(name))) {
    db.close();
    throw Error('The fenced sketchbook is incomplete. Its records have been preserved.');
  }
  return db;
}

export async function* legacyBatches(db, name, size = 32) {
  if (!db || !db.objectStoreNames.contains(name)) return;
  let last;
  for (;;) {
    const table = db.transaction(name,'readonly').objectStore(name);
    const range = last === undefined ? null : IDBKeyRange.lowerBound(last,true);
    const [keys, values] = await Promise.all([request(table.getAllKeys(range,size)),request(table.getAll(range,size))]);
    if (!keys.length) return;
    yield keys.map((key,i) => [key,values[i]]);
    if (keys.length < size) return;
    last = keys.at(-1);
  }
}

export async function inspectLegacy(db) {
  const counts = {}, budget = await navigator.storage?.estimate?.() || {};
  for (const name of legacyTables) {
    counts[name] = db?.objectStoreNames.contains(name)
      ? await request(db.transaction(name).objectStore(name).count()) : 0;
  }
  const revision = counts.state ? await request(db.transaction('state').objectStore('state').get('revision')) : 0;
  return {
    version:db?.version ?? null, counts, revision:revision ?? 0,
    freeBytes:budget.quota === undefined ? null : Math.max(0,budget.quota - (budget.usage || 0)),
  };
}
