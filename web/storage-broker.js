// Only the tab holding the Web Lock may create a worker for this sketchbook.
const version = 1;
const resource = 'drawing-studio.sketchbook-writer';
const pending = new Map();
let channel, client, owner, worker, releaseLock, timer, electing = false;

export class StorageUnavailableError extends Error {
  constructor(message, code = 'unavailable') {
    super(message);
    this.name = 'StorageUnavailableError';
    this.code = code;
  }
}

function send(message) {
  const packet = { ...message, version, from: client };
  if (packet.to === client) receive(packet);
  else channel.postMessage(packet);
}

function settle(id, value, failure) {
  const task = pending.get(id);
  if (!task) return;
  pending.delete(id);
  clearTimeout(task.timeout);
  if (!pending.size) {
    clearInterval(timer);
    timer = undefined;
  }
  if (failure) {
    const error = failure.code ? new StorageUnavailableError(failure.message, failure.code) : Error(failure.message);
    task.reject(error);
  } else task.resolve(value);
}

function release() {
  if (!worker) return;
  worker.terminate();
  worker = undefined;
  owner = undefined;
  releaseLock?.();
  releaseLock = undefined;
  channel.postMessage({ type: 'released', version, from: client });
}

function deliver(task) {
  if (!owner || task.epoch === owner.epoch) return;
  task.epoch = owner.epoch;
  send({ type: 'request', to: owner.tab, epoch: owner.epoch, ...task.request });
}

function receive(packet) {
  if (!packet || (packet.to && packet.to !== client)) return;
  if (packet.version !== version) return;
  switch (packet.type) {
    case 'locate':
      if (worker) send({ type: 'owner', to: packet.from, epoch: owner.epoch });
      break;
    case 'owner':
      if (worker && packet.from !== client) return;
      owner = { epoch: packet.epoch, tab: packet.from };
      for (const task of pending.values()) deliver(task);
      break;
    case 'request':
      if (worker && packet.epoch === owner.epoch)
        worker.postMessage({ id: packet.id, command: packet.command, args: packet.args, replyTo: packet.from });
      break;
    case 'reply':
      if (pending.get(packet.id)?.epoch === packet.epoch) settle(packet.id, packet.value, packet.error);
      break;
    case 'released':
      if (owner?.tab === packet.from && !worker) owner = undefined;
      if (pending.size) elect();
      break;
  }
}

async function elect() {
  if (!pending.size || electing || worker) return;
  electing = true;
  try {
    await navigator.locks.request(resource, { ifAvailable: true }, async (lock) => {
      if (!lock || !pending.size) return;
      // Publish the new owner only after its handlers and release path are installed.
      const epoch = crypto.randomUUID();
      const held = new Promise((resolve) => (releaseLock = resolve));
      worker = new Worker('/storage-worker.js', { type: 'module', name: resource });
      owner = { epoch, tab: client };
      worker.onmessage = ({ data }) => send({
        type: 'reply', to: data.replyTo, epoch, id: data.id, value: data.value,
        error: data.error ? { message: data.error, code: data.code } : undefined,
      });
      worker.onerror = () => {
        channel.postMessage({ type: 'worker-error', version, from: client, epoch });
        failWorker(epoch);
        release();
      };
      channel.postMessage({ type: 'owner', version, from: client, epoch });
      for (const task of pending.values()) deliver(task);
      await held;
    });
  } catch (error) {
    for (const id of pending.keys()) settle(id, null, { code: 'permission', message: error.message });
  } finally {
    electing = false;
  }
}

function failWorker(epoch) {
  for (const [id, task] of pending)
    if (task.epoch === epoch) settle(id, null, {
      code: 'unavailable', message: 'The sketchbook worker stopped. Reopen this page to retry or recover your work.',
    });
}

function connect() {
  if (channel) return;
  if (!globalThis.isSecureContext || !navigator.locks || !globalThis.BroadcastChannel || !globalThis.Worker)
    throw new StorageUnavailableError('This browser cannot coordinate a durable sketchbook. Lessons and printing are available.');
  client = crypto.randomUUID();
  channel = new BroadcastChannel(resource);
  channel.onmessage = ({ data }) => {
    if (data?.type === 'worker-error' && data.version === version) failWorker(data.epoch);
    else receive(data);
  };
  // Release synchronously so a frozen page cannot strand another tab's requests.
  addEventListener('pagehide', release);
  document.addEventListener('freeze', release);
}

export async function storageCommand(command, args = {}, requestId) {
  connect();
  requestId ??= crypto.randomUUID();
  if (pending.has(requestId)) throw Error('This sketchbook request is already running.');
  return new Promise((resolve, reject) => {
    const task = { request: { id: requestId, command, args }, resolve, reject };
    pending.set(requestId, task);
    task.timeout = setTimeout(() => settle(requestId, null, {
      code: 'busy', message: 'The sketchbook did not confirm this request. Reopen the other Studio tab or retry.',
    }), 120000);
    const locate = () => {
      // A crashed renderer may release the Web Lock without sending a farewell.
      if (!worker) {
        channel.postMessage({ version, type: 'locate', from: client });
        elect();
      }
    };
    deliver(task);
    locate();
    timer ??= setInterval(locate, 1000);
  });
}

export const probeStorage = () => storageCommand('probe');
