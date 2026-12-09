import init, { RelateDb } from './relate/relate.js';

const runtime = init();

function execute(db, statement, parameters) {
  const result = JSON.parse(db.execute(statement, JSON.stringify(parameters)));
  if (result.error) throw Error(result.error);
  return result.rows;
}

// This checks real persistence, including reopening; exposing the OPFS APIs alone is insufficient.
async function probe() {
  await runtime;
  const name = 'studio-probe-' + crypto.randomUUID();
  const uri = 'opfs://' + name;
  let db;
  try {
    db = await RelateDb.open(uri);
    execute(db, 'CREATE (:Probe {id:$id})', { id: name });
    db.free();
    db = undefined;
    db = await RelateDb.open(uri);
    const rows = execute(db, 'MATCH (p:Probe {id:$id}) RETURN p.id AS id', { id: name });
    if (rows.length !== 1 || rows[0].id !== name) throw Error('The stored test record could not be reopened.');
    return true;
  } finally {
    db?.free();
    const root = await navigator.storage?.getDirectory?.();
    if (root) {
      const directory = await root.getDirectoryHandle('relate').catch(() => null);
      if (directory) await directory.removeEntry(name, { recursive: true }).catch(() => {});
    }
  }
}

self.onmessage = async ({ data }) => {
  try {
    if (data.command !== 'probe') throw Error('Unknown storage command.');
    self.postMessage({ id: data.id, value: await probe() });
  } catch (error) {
    self.postMessage({ id: data.id, error: String(error.message || error) });
  }
};
