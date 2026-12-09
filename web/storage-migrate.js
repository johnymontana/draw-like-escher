import {
  catalog,
  createGeneration,
  publish,
  query,
  records,
  transaction,
  writeRecord,
} from './storage-graph.js';
import { encodeChange } from './storage-codec.js';
import { digestBytes, readPhoto } from './storage-media.js';
import {
  openLegacy,
  fenceLegacy,
  inspectLegacy,
  legacyBatches,
  legacyTables,
} from './storage-legacy.js';
import { validateBookSettings } from './library-validation.js';
import { validatePage } from './library-store.js';

const version = 1;
const markerName = 'drawing-studio-library.json';
const damage = (message) => Object.assign(new Error(message), { code: 'damage' });
const canonical = (value) =>
  JSON.stringify(value, (_k, v) =>
    v && typeof v === 'object' && !Array.isArray(v)
      ? Object.fromEntries(Object.entries(v).sort(([a], [b]) => (a < b ? -1 : a > b ? 1 : 0)))
      : v
  );
async function hash(value) {
  return digestBytes(new TextEncoder().encode(canonical(value)));
}
async function marker(root) {
  let handle;
  try {
    handle = await root.getFileHandle(markerName);
  } catch (e) {
    if (e.name === 'NotFoundError') return null;
    throw e;
  }
  const bytes = await (await handle.getFile()).text();
  let record;
  try {
    record = JSON.parse(bytes);
  } catch {
    throw damage('The migration marker is unreadable. Open recovery to inspect retained copies.');
  }
  if (record?.version !== version || typeof record.generation !== 'string' || !record.generation)
    throw damage('The sketchbook migration marker is damaged. Preserve this origin for recovery.');
  return record;
}
async function writeMarker(root, record) {
  const handle = await root.getFileHandle(markerName, { create: true });
  const writer = await handle.createWritable();
  try {
    await writer.write(JSON.stringify(record));
    await writer.close();
  } catch (e) {
    await writer.abort().catch(() => {});
    throw e;
  }
}
async function preflight(source) {
  const info = await inspectLegacy(source);
  let mediaBytes = 0;
  for (const table of ['originals', 'drafts'])
    for await (const batch of legacyBatches(source, table)) {
      for (const [, v] of batch) mediaBytes += table === 'originals' ? v.size : v.photo?.size || 0;
    }
  if (info.freeBytes !== null && info.freeBytes < mediaBytes + info.counts.pages * 2048) {
    throw Object.assign(
      Error('Insufficient space to copy this sketchbook. Export or free storage before retrying.'),
      { code: 'quota' }
    );
  }
}
async function sourceEntry(table, key, value) {
  if (typeof key !== 'string' || !key) throw damage('A legacy record has an unrecognized key.');
  if (table === 'pages') {
    validatePage(value);
    if (key !== value.id) throw damage('A page has a mismatched identity.');
  }
  if (
    table === 'drafts' &&
    (!value.page?.id || (value.edit_version != null && !Number.isSafeInteger(value.edit_version)))
  )
    throw damage('A legacy draft has an unreadable identity or version.');
  return encodeChange({ table, key, value });
}
async function compareAndCopy(db, native, source, initial, hook) {
  const { generation } = initial;
  const seenPhotos = new Set(),
    needed = new Set(),
    pages = [],
    settings = Object.create(null);
  const manifest = {};
  for (const table of legacyTables) {
    let copied = 0,
      chain = '';
    const [checkpoint] = query(
      db,
      'MATCH (j:StudioJournal {generation:$generation,bucket:$table}) RETURN j.copied AS copied,j.hash AS hash',
      { generation, table }
    );
    for await (const batch of legacyBatches(source, table)) {
      const writes = [];
      for (const [key, value] of batch) {
        if (table === 'pages') {
          pages.push(value);
          if (value.media) needed.add(value.media.digest);
        }
        if (table === 'settings') settings[key] = value;
        if (table === 'originals') seenPhotos.add(key);
        const row = await sourceEntry(table, key, value);
        writes.push(row);
      }
      const next = copied + writes.length;
      chain = await hash([chain, writes]);
      if (!checkpoint || next > checkpoint.copied) {
        transaction(db, () => {
          for (const { key, value } of writes)
            writeRecord(db, native, generation, table, key, value);
          query(
            db,
            'MERGE (j:StudioJournal {generation:$generation,bucket:$table}) SET j.copied=$copied,j.hash=$chain',
            { generation, table, copied: next, chain }
          );
        });
        await hook('batch', table, next);
      } else if (next === checkpoint.copied && chain !== checkpoint.hash)
        throw damage('The frozen source changed. Migration stopped before publication.');
      copied = next;
    }
    if (checkpoint && copied < checkpoint.copied)
      throw damage('The source is missing previously copied records.');
    manifest[table] = { count: copied, hash: chain };
    const target = records(db, generation, table);
    let actual = '';
    for (let i = 0; i < target.length; i += 32) {
      const rows = target.slice(i, i + 32).map(([key, value]) => ({ table, key, value }));
      for (const { value } of rows) {
        if (table === 'originals') await readPhoto(value);
        else if (table === 'drafts' && value.photoRef) await readPhoto(value.photoRef);
      }
      actual = await hash([actual, rows]);
    }
    if (target.length !== copied || chain !== actual)
      throw damage('The copied ' + table + ' did not match its source. The legacy book is intact.');
  }
  for (const digest of needed)
    if (!seenPhotos.has(digest))
      throw damage('A drawing is missing its original. Recover the source before migration.');
  for (const digest of seenPhotos)
    if (!needed.has(digest))
      throw damage('An unattached original needs recovery. The source has been preserved.');
  validateBookSettings(settings, pages);
  return hash(manifest);
}
export async function migrateLegacy(db, native, hook = async () => {}) {
  if (catalog(db)) return;
  const root = await navigator.storage.getDirectory();
  const previous = await marker(root);
  if (previous?.active)
    throw damage(
      'The previously active OPFS catalog is missing. Recover it before opening this sketchbook.'
    );
  let journal = query(
    db,
    'MATCH (g:StudioGeneration) RETURN g.key AS generation,g.source AS source,g.format AS format,g.published AS published'
  );
  if (journal.some((g) => g.published != null))
    throw damage(
      'A published generation exists without its active selector. Open recovery before saving.'
    );
  if (
    journal.length > 1 ||
    (journal.length &&
      (!previous || journal[0].generation !== previous.generation || journal[0].format !== version))
  )
    throw damage('Found an existing OPFS generation without a valid selector. Open recovery.');
  if (!journal.length && query(db, 'MATCH(n) RETURN count(n) AS n')[0].n)
    throw damage('Existing sketchbook records have no valid migration journal. Open recovery.');
  // Active OPFS catalogs never enter migration. Check the release switch before
  // inspecting or fencing a dormant profile, including a previously interrupted copy.
  if ('__STUDIO_MIGRATION_MODE__' === 'paused')
    throw Object.assign(Error('Sketchbook setup is paused for this release.'), { code: 'paused' });
  const old = await openLegacy();
  try {
    await preflight(old);
  } finally {
    old?.close();
  }
  const source = await fenceLegacy();
  try {
    const info = await inspectLegacy(source);
    const identity = await hash([info.counts, info.revision, [...source.objectStoreNames]]);
    const generation = previous?.generation || crypto.randomUUID();
    if (previous && previous.source !== identity)
      throw damage('The fenced source changed. Open recovery.');
    if (!previous)
      await writeMarker(root, { version, generation, source: identity, active: false });
    if (!journal.length)
      transaction(db, () => {
        createGeneration(db, generation);
        query(
          db,
          'MATCH(g:StudioGeneration {key:$generation}) SET g.source=$identity,g.format=$version',
          { generation, identity, version }
        );
      });
    else if (journal[0].source !== identity)
      throw damage('The existing migration journal identifies a different source.');
    await hook('fenced');
    const signature = await compareAndCopy(db, native, source, { generation }, hook);
    await hook('verified');
    transaction(db, () => {
      if (catalog(db))
        throw Object.assign(new Error('Another client published a sketchbook during migration.'), {
          code: 'busy',
        });
      publish(db, generation, info.revision);
      query(
        db,
        "MATCH(c:StudioCatalog {key:'book'}) SET c.import_hash=$signature,c.migration=$identity",
        { signature, identity }
      );
    });
    await hook('published');
    await writeMarker(root, { version, generation, source: identity, active: true });
  } finally {
    source.close();
  }
}
