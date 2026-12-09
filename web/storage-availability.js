// Only teaching content may supply defaults for unavailable private storage.
const messages = {
  paused: 'Sketchbook setup is temporarily paused. Your existing drawings are preserved. You can read or print lessons and export previous work in Sketchbook recovery.',
  unavailable: 'This browser cannot open a durable sketchbook. You can read and print lessons here.',
  busy: 'Another Studio tab is using this sketchbook. Return to that tab or retry.',
  quota: 'This device has insufficient space for the sketchbook. Free space and retry.',
  permission: 'This browser denied access to the sketchbook. Review the site’s storage permission and retry.',
  damage: 'The sketchbook could not be verified. Keep its site data and open recovery.',
};
let failure;
export const storageProblem = () => failure;

export function rememberStorageFailure(error) {
  if (!Object.hasOwn(messages, error?.code)) return false;
  failure = messages[error.code];
  return true;
}

export async function teachingValue(action, fallback) {
  try {
    return await action();
  } catch (error) {
    if (!rememberStorageFailure(error)) throw error;
    return fallback;
  }
}

export function storageNotice() {
  const section = document.createElement('aside');
  section.className = 'storage-notice';
  section.setAttribute('aria-label', 'Sketchbook availability');
  const message = document.createElement('p');
  message.setAttribute('role', 'status');
  message.textContent = failure;
  const recovery = document.createElement('a');
  recovery.href = '/sketchbook/recovery';
  recovery.dataset.route = '';
  recovery.textContent = 'Sketchbook recovery';
  const retry = document.createElement('button');
  retry.type = 'button';
  retry.textContent = 'Retry storage';
  retry.onclick = () => location.reload();
  section.append(message, recovery, retry);
  return section;
}
