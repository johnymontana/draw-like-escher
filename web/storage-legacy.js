// This bridge is only for recognizing, fencing and recovering an existing sketchbook.
const databaseName = 'drawing-studio.sketchbook';
const handoffGraceMs = 1500;
export const legacyTables = ['pages', 'originals', 'settings', 'drafts', 'state'];
export const legacyFenceVersion = 3;
const request = (r) =>
  new Promise((ok, no) => {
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
  try {
    db = await request(r);
  } catch (e) {
    if (absent && e.name === 'AbortError') return null;
    throw e;
  }
  db.onversionchange = () => db.close();
  if (db.version > legacyFenceVersion) {
    db.close();
    throw Error(
      'A newer studio owns this sketchbook. Open it with that version to recover your work.'
    );
  }
  validateLayout(db, db.version);
  return db;
}

function validateLayout(db, version) {
  const names = [...db.objectStoreNames];
  const expected = version === 1 ? legacyTables.slice(0, 4) : legacyTables;
  const invalid =
    names.some((name) => !legacyTables.includes(name)) ||
    (version < legacyFenceVersion && expected.some((name) => !names.includes(name))) ||
    (version === legacyFenceVersion &&
      names.length > 0 &&
      legacyTables.slice(0, 4).some((name) => !names.includes(name)));
  if (invalid) {
    db.close();
    throw Object.assign(
      Error('Unrecognized legacy sketchbook layout. Its records have been preserved.'),
      { code: 'damage' }
    );
  }
}

// Caller preflights OPFS and space first. A successful return has drained every earlier
// read/write transaction. This metadata-only upgrade permanently fences v1/v2 callers.
export async function fenceLegacy({ onBlocked } = {}) {
  const r = indexedDB.open(databaseName, legacyFenceVersion);
  return new Promise((resolve, reject) => {
    let cancelled = false;
    let invalid;
    let blockedTimer;
    r.onblocked = () => {
      // A connection that has started closing can still be draining its last transaction.
      blockedTimer = setTimeout(() => {
        cancelled = true;
        const error = Object.assign(
          Error(
            'Close the other Drawing Studio tabs so the existing sketchbook can be transferred. Then retry.'
          ),
          { code: 'busy' }
        );
        reject(error);
        onBlocked?.(error);
      }, handoffGraceMs);
    };
    r.onupgradeneeded = ({ oldVersion }) => {
      clearTimeout(blockedTimer);
      if (!cancelled && oldVersion > 0) {
        try {
          validateLayout(r.result, oldVersion);
        } catch (e) {
          invalid = e;
        }
      }
      // IDB offers no way to withdraw an open request while it is blocked.
      // Abort its eventual upgrade so a reported failure cannot fence a later save.
      if (cancelled || invalid) r.transaction.abort();
    };
    r.onerror = () => {
      clearTimeout(blockedTimer);
      const e = r.error;
      reject(
        invalid ||
          (e.name === 'VersionError'
            ? Object.assign(
                Error(
                  'A newer Studio owns this sketchbook. Open it with that version to recover your work.'
                ),
                { code: 'damage' }
              )
            : e)
      );
    };
    r.onsuccess = () => {
      clearTimeout(blockedTimer);
      const db = r.result;
      if (cancelled) {
        db.close();
        return;
      }
      db.onversionchange = () => db.close();
      try {
        validateLayout(db, db.version);
        resolve(db);
      } catch (e) {
        reject(e);
      }
    };
  });
}

// Await completion before closing the preflight connection or requesting the writer fence.
// IndexedDB can resolve all individual reads while still holding the transaction open.
async function readStore(db, name, read) {
  const tx = db.transaction(name, 'readonly');
  const completed = new Promise((resolve, reject) => {
    tx.oncomplete = resolve;
    tx.onabort = () => reject(tx.error || new Error('The legacy sketchbook read was interrupted.'));
  });
  const [result] = await Promise.all([read(tx.objectStore(name)), completed]);
  return result;
}

export async function* legacyBatches(db, name, size = 32) {
  if (!db || !db.objectStoreNames.contains(name)) return;
  let last;
  for (;;) {
    const range = last === undefined ? null : IDBKeyRange.lowerBound(last, true);
    const [keys, values] = await readStore(db, name, (table) =>
      Promise.all([request(table.getAllKeys(range, size)), request(table.getAll(range, size))])
    );
    if (!keys.length) return;
    yield keys.map((key, i) => [key, values[i]]);
    if (keys.length < size) return;
    last = keys.at(-1);
  }
}

export async function inspectLegacy(db) {
  const counts = {},
    budget = (await navigator.storage?.estimate?.()) || {};
  for (const name of legacyTables) {
    counts[name] = db?.objectStoreNames.contains(name)
      ? await readStore(db, name, (table) => request(table.count()))
      : 0;
  }
  const revision = counts.state
    ? await readStore(db, 'state', (table) => request(table.get('revision')))
    : 0;
  return {
    version: db?.version ?? null,
    counts,
    revision: revision ?? 0,
    freeBytes: budget.quota === undefined ? null : Math.max(0, budget.quota - (budget.usage || 0)),
  };
}
