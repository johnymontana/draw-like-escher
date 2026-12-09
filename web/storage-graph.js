// Only the dedicated storage worker owns this connection. The generation prefix
// allows a complete replacement to be verified before publishing the catalog.
export const tableNames = ['pages', 'settings', 'drafts', 'originals', 'state'];
export const storageVersion = 1;

export function query(db, text, params = {}) {
  const result = JSON.parse(db.execute(text, JSON.stringify(params)));
  if (result.error) throw Error(result.error);
  return result.rows;
}
export function transaction(db, action) {
  db.begin();
  try {
    const result = action();
    db.commit();
    return result;
  } catch (e) {
    try {
      db.rollback();
    } catch {
      /* A failed commit may have closed the transaction. */
    }
    throw e;
  }
}
function one(rows) {
  if (rows.length !== 1) throw Error('The sketchbook no longer matches this change.');
  return rows[0];
}
export function installSchema(db, native) {
  for (const statement of native.schema.split(';').filter((s) => s.trim())) query(db, statement);
  for (const label of ['StudioCatalog', 'StudioRecord', 'StudioReceipt', 'StudioGeneration']) {
    query(
      db,
      'CREATE CONSTRAINT sketch_' +
        label +
        ' IF NOT EXISTS FOR (n:' +
        label +
        ') REQUIRE n.key IS UNIQUE'
    );
  }
}
export function catalog(db) {
  const rows = query(
    db,
    "MATCH (c:StudioCatalog {key:'book'}) RETURN c.version AS version,c.active AS active,c.revision AS revision"
  );
  if (!rows.length) return null;
  const state = one(rows);
  if (state.version !== storageVersion || !state.active || !Number.isSafeInteger(state.revision)) {
    throw Object.assign(
      Error('This sketchbook needs recovery or a newer studio. Its files have been preserved.'),
      { code: 'damage' }
    );
  }
  const selected = query(db, 'MATCH (g:StudioGeneration {key:$generation}) RETURN g.key AS id', {
    generation: state.active,
  });
  if (selected.length !== 1) {
    throw Object.assign(
      Error(
        'The saved sketchbook selector is damaged. Open recovery to inspect its retained copies.'
      ),
      { code: 'damage' }
    );
  }
  return state;
}
export function publish(db, generation, revision) {
  one(
    query(
      db,
      "MATCH (g:StudioGeneration {key:$generation}) MERGE (c:StudioCatalog {key:'book'}) SET g.published=$revision,c.version=$version,c.active=g.key,c.revision=$revision RETURN c.active AS id",
      { generation, revision, version: storageVersion }
    )
  );
}
export function createGeneration(db, generation) {
  query(db, 'MERGE (:StudioGeneration {key:$generation})', { generation });
}
function pageParams(generation, page) {
  const base = generation + '/';
  return {
    ...page,
    attempt_id: base + page.id,
    exercise_key: base + [page.lesson_id, page.version, page.exercise_id].join('/'),
    criterion_key: base + [page.lesson_id, page.version, page.criterion_id].join('/'),
    // Native saves pin these authored fields and compare their old wording.
    ...page.judgment,
    practice_only: page.practice_only ?? null,
    payload: JSON.stringify(page),
    paper_page: page.paper_page ?? null,
  };
}
function removePage(db, id) {
  query(db, 'MATCH (a:Attempt {id:$id})-[:HAS_EVIDENCE]->(j:Judgment) DETACH DELETE j', { id });
  query(db, 'MATCH (a:Attempt {id:$id}) DETACH DELETE a', { id });
}
export function writeRecord(db, native, generation, table, key, value) {
  if (table === 'pages') {
    if (key !== value.id) throw Error('The stored page identity does not match its key.');
    const params = pageParams(generation, value);
    removePage(db, params.attempt_id);
    one(query(db, native.exercise, params));
    one(query(db, native.create_attempt, params));
    if (value.project_id) one(query(db, native.attach_project, params));
    if (value.media)
      one(
        query(db, native.attach_media, {
          attempt_id: params.attempt_id,
          ...value.media,
          framing: JSON.stringify(value.framing ?? null),
        })
      );
    one(
      query(
        db,
        'MATCH (a:Attempt {id:$id}) SET a.generation=$g,a.page_key=$key RETURN a.id AS id',
        { id: params.attempt_id, g: generation, key }
      )
    );
    return;
  }
  if (!tableNames.includes(table)) throw Error('Unknown sketchbook table.');
  query(
    db,
    'MERGE (r:StudioRecord {key:$id}) SET r.generation=$g,r.bucket=$table,r.record_key=$key,r.payload=$payload',
    {
      id: JSON.stringify([generation, table, key]),
      g: generation,
      table,
      key,
      payload: JSON.stringify(value),
    }
  );
}
export function deleteRecord(db, generation, table, key) {
  if (table === 'pages') return removePage(db, generation + '/' + key);
  query(db, 'MATCH (r:StudioRecord {key:$id}) DELETE r', {
    id: JSON.stringify([generation, table, key]),
  });
}
export function records(db, generation, table, key) {
  const params = { g: generation, table, key: key ?? null };
  if (!tableNames.includes(table)) throw Error('Unknown sketchbook table.');
  const rows =
    table === 'pages'
      ? query(
          db,
          'MATCH (a:Attempt {generation:$g}) WHERE $key IS NULL OR a.page_key=$key RETURN a.page_key AS key,a.payload AS payload ORDER BY key',
          params
        )
      : query(
          db,
          'MATCH (r:StudioRecord {generation:$g,bucket:$table}) WHERE $key IS NULL OR r.record_key=$key RETURN r.record_key AS key,r.payload AS payload ORDER BY key',
          params
        );
  return rows.map((row) => [row.key, JSON.parse(row.payload)]);
}
// No await is permitted between validation and commit acknowledgment.
export function commitChanges(
  db,
  native,
  { generation, revision, changes, operation, signature, replace = false }
) {
  return transaction(db, () => {
    const [receipt] = query(
      db,
      'MATCH (r:StudioReceipt {key:$operation}) RETURN r.signature AS signature,r.revision AS revision',
      { operation }
    );
    if (receipt) {
      if (receipt.signature !== signature)
        throw Error('Conflicting reuse of a sketchbook command ID.');
      return { revision: receipt.revision };
    }
    const current = catalog(db);
    if (current?.active !== generation || current.revision !== revision) return { conflict: true };
    const dest = replace ? crypto.randomUUID() : generation;
    if (replace) {
      createGeneration(db, dest);
      // A restore can reintroduce selected pages and explicitly clears their
      // tombstones. Keep all other deletion markers to reject stale clients.
      for (const [key, value] of records(db, generation, 'state')) {
        if (key !== 'revision') writeRecord(db, native, dest, 'state', key, value);
      }
    }
    for (const { table, key, value, remove } of changes) {
      if (remove) deleteRecord(db, dest, table, key);
      else writeRecord(db, native, dest, table, key, value);
    }
    publish(db, dest, revision + 1);
    query(db, 'CREATE (:StudioReceipt {key:$operation,revision:$revision,signature:$signature})', {
      operation,
      revision: revision + 1,
      signature,
    });
    return { revision: revision + 1 };
  });
}
