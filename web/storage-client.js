// A read view is pinned by generation and revision. A change derived from that
// view is retried on conflict rather than executing UI callbacks in the worker.
import { StorageUnavailableError, storageCommand } from './storage-broker.js';

export async function graphTransaction(names, mode, action) {
  const write = mode === 'readwrite';
  if (write && navigator.locks) {
    // The command broker serializes each worker request. Hold a separate fair
    // Web Lock while a tab reads, runs its update callback, and publishes, so a
    // rapid sequence in the owner tab cannot starve a forwarded writer.
    try {
      return await navigator.locks.request('drawing-studio.sketchbook-transaction', () =>
        applyTransaction(names, true, action)
      );
    } catch (error) {
      if (['NotAllowedError', 'SecurityError'].includes(error.name)) {
        throw new StorageUnavailableError(
          'Permission to open the sketchbook was denied.',
          'permission'
        );
      }
      throw error;
    }
  }
  return applyTransaction(names, write, action);
}

async function applyTransaction(names, write, action) {
  for (let attempt = 0; attempt < 24; attempt++) {
    const view = await storageCommand('view');
    const changes = new Map();
    const tables = new Map();
    const cleared = new Set();
    let conflicted = false;
    async function fetchRows(table, key, keysOnly = false) {
      const result = await storageCommand('records', { ...view, table, key, keysOnly });
      if (result.conflict) {
        conflicted = true;
        throw Error('Sketchbook changed during read.');
      }
      return result.rows;
    }
    function table(name) {
      if (!names.includes(name) && name !== 'state')
        throw Error('Table is outside this operation.');
      if (tables.has(name)) return tables.get(name);
      const edits = new Map();
      changes.set(name, edits);
      async function lookup(key, keysOnly) {
        if (name === 'state' && key === 'revision') return view.revision;
        if (edits.has(key)) {
          const change = edits.get(key);
          return change.remove ? undefined : keysOnly ? key : change.value;
        }
        if (cleared.has(name)) return undefined;
        const [row] = await fetchRows(name, key, keysOnly);
        return row?.[keysOnly ? 0 : 1];
      }
      async function entries(keysOnly) {
        const rows = new Map(cleared.has(name) ? [] : await fetchRows(name, undefined, keysOnly));
        for (const [key, change] of edits) {
          if (change.remove) rows.delete(key);
          else rows.set(key, change.value);
        }
        return [...rows].sort(([a], [b]) => (a < b ? -1 : a > b ? 1 : 0));
      }
      function edit(key, value, remove = false) {
        if (!write || (name === 'state' && key === 'revision'))
          throw Error('This record is read-only.');
        if (typeof key !== 'string' || !key.length) throw Error('Missing sketchbook key.');
        edits.set(key, { table: name, key, ...(remove ? { remove: true } : { value }) });
        return key;
      }
      const api = {
        get: (key) => lookup(key, false),
        getKey: (key) => lookup(key, true),
        getAll: async () => (await entries(false)).map(([, v]) => v),
        getAllKeys: async () => (await entries(true)).map(([key]) => key),
        count: async () => (await entries(true)).length,
        put: (v, key) => edit(key, v),
        add: (v, key) => edit(key, v),
        delete: (key) => edit(key, null, true),
        clear: () => {
          if (!write) throw Error('Read-only transaction.');
          cleared.add(name);
          edits.clear();
        },
      };
      tables.set(name, api);
      return api;
    }
    let value;
    try {
      value = await action(table);
    } catch (e) {
      if (conflicted) continue;
      throw e;
    }
    if (!write) return value;
    const operations = [...changes.values()].flatMap((edits) => [...edits.values()]);
    if (cleared.size && cleared.size !== 4)
      throw Error('A complete restore must replace all four sketchbook collections.');
    const result = await storageCommand('commit', {
      ...view,
      changes: operations,
      replace: cleared.size === 4,
    });
    if (!result.conflict) return value;
  }
  throw Error('The sketchbook is busy in another tab. Retry your change.');
}
