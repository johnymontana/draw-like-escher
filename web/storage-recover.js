import { query, records } from './storage-graph.js';
import { readPhoto } from './storage-media.js';
import { validateBookSettings } from './library-validation.js';
import { validatePage } from './library-store.js';

// These reads deliberately bypass initialization, migration and reconciliation.
// A missing selector can still leave independently published generations intact.
export function recoverable(db) {
  const [selector] = query(db, "MATCH (c:StudioCatalog {key:'book'}) RETURN c.active AS active");
  return query(
    db,
    'MATCH(g:StudioGeneration) WHERE g.published IS NOT NULL RETURN g.key AS generation,g.published AS revision ORDER BY revision DESC'
  ).map((row) => ({ ...row, active: row.generation === selector?.active }));
}
export async function recoverRecords(db, generation) {
  if (!recoverable(db).some((row) => row.generation === generation))
    throw Error('There is no verified publication for this sketchbook generation.');
  const pages = records(db, generation, 'pages').map(([, p]) => p);
  const settings = Object.fromEntries(records(db, generation, 'settings'));
  validateBookSettings(settings, pages);
  const refs = new Map(records(db, generation, 'originals')),
    media = new Map();
  for (const page of pages) {
    validatePage(page);
    if (page.media && !media.has(page.media.digest)) {
      const ref = refs.get(page.media.digest);
      if (!ref || ref.digest !== page.media.digest)
        throw Error('An original is missing in this generation. Keep its files for recovery.');
      media.set(ref.digest, await readPhoto(ref));
    }
  }
  return { pages, settings, media };
}
