import init, { RelateDb } from './relate/relate.js';

import { isWasmTrap } from './relate/trap.js';

let runtime, ready, database, dispatch, queue = Promise.resolve();
const initialize = () => (runtime ??= init());

function execute(db, statement, parameters) {
  const result = JSON.parse(db.execute(statement, JSON.stringify(parameters)));
  if (result.error) throw Error(result.error);
  return result.rows;
}

// This checks real persistence, including reopening; exposing the OPFS APIs alone is insufficient.
async function probe() {
  await initialize();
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
    await cleanProbe(name);
  }
}

async function cleanProbe(name) {
  try {
    const root = await navigator.storage.getDirectory();
    const directory = await root.getDirectoryHandle('relate');
    await directory.removeEntry(name, { recursive: true });
  } catch {
    // An unsupported or restricted filesystem may not have created the scratch directory.
  }
}

function ensureReady() {
  ready ??= probe().catch((error) => {
    ready = undefined;
    if (isWasmTrap(error)) throw error;
    throw Object.assign(new Error(String(error.message || error)), {
      code: issueCode(error) || 'unavailable',
    });
  });
  return ready;
}

function issueCode(error) {
  if (error.code && typeof error.code === 'string') return error.code;
  const detail = String(error);
  if (/quota|disk full|no space/i.test(detail)) return 'quota';
  if (/locked|busy/i.test(detail)) return 'busy';
  if (/permission|notallowed|securityerror|denied/i.test(detail)) return 'permission';
  if (/checksum|corrupt|damaged|unknown schema|invalid catalog|recovery|catalog selector|legacy sketchbook layout|legacy book is intact|source changed/i.test(detail)) return 'damage';
  if (/not available|not supported|does not support|unsupported|not a function|wasm.*compile|WebAssembly/i.test(detail)) return 'unavailable';
}

async function handle({ id, command, args, replyTo }) {
  try {
    if (command === 'probe') {
      await ensureReady();
      self.postMessage({ id, replyTo, value: true });
      return;
    }
    await ensureReady();
    dispatch ??= (await import('./storage-engine.js')).dispatchStorage;
    database ??= await RelateDb.open('opfs://drawing-studio');
    const value = await dispatch(database, command, args, id);
    self.postMessage({ id, replyTo, value });
  } catch (error) {
    if (isWasmTrap(error)) {
      // A poisoned WASM instance cannot safely process later requests.
      setTimeout(() => { throw error; });
      return;
    }
    self.postMessage({ id, replyTo, code: issueCode(error), error: String(error.message || error) });
  }
}

// Serialize the entire command, including asynchronous file staging and opening.
self.onmessage = ({ data }) => { queue = queue.then(() => handle(data)); };
