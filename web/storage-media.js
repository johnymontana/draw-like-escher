// Immutable originals live outside the Relate store. The single graph writer
// stages and verifies a file before the transaction that makes it reachable.
export const mediaLimit = 128 * 1024 * 1024;
const hex = /^[a-f0-9]{64}$/;
export async function digestBytes(bytes) {
  const hash = await crypto.subtle.digest('SHA-256', bytes);
  return Array.from(new Uint8Array(hash), (b) => b.toString(16).padStart(2, '0')).join('');
}
async function mediaRoot() {
  const root = await navigator.storage.getDirectory();
  return root.getDirectoryHandle('drawing-studio-originals', { create: true });
}
async function entry(dir, name) {
  try {
    return await dir.getFileHandle(name);
  } catch (e) {
    if (e.name === 'NotFoundError') return null;
    throw e;
  }
}
async function validate(blob) {
  if (!(blob instanceof Blob) || !blob.size || blob.size > mediaLimit)
    throw Error('Choose a PNG or JPEG of up to 128 MiB.');
  const head = new Uint8Array(await blob.slice(0, 8).arrayBuffer());
  const png = [137, 80, 78, 71, 13, 10, 26, 10].every((v, i) => head[i] === v);
  const jpeg = head[0] === 255 && head[1] === 216 && head[2] === 255;
  if (!png && !jpeg) throw Error('The original is not a PNG or JPEG.');
  const bitmap = await createImageBitmap(blob, { imageOrientation: 'from-image' });
  bitmap.close();
  return png ? 'image/png' : 'image/jpeg';
}
export async function stagePhoto(blob, expected) {
  const mime = await validate(blob);
  const digest = await digestBytes(await blob.arrayBuffer());
  if (expected !== undefined && digest !== expected)
    throw Error('The original photo checksum has changed.');
  const dir = await mediaRoot();
  let handle = await entry(dir, digest);
  if (handle) {
    const prior = await handle.getFile();
    if (prior.size === blob.size && (await digestBytes(await prior.arrayBuffer())) === digest)
      return { digest, mime, size: blob.size };
  } else handle = await dir.getFileHandle(digest, { create: true });
  // WritableFileStream stages changes privately until close; a newly created
  // empty file after interruption is unreachable and is removed by reconciliation.
  const writer = await handle.createWritable();
  try {
    await writer.write(blob);
    await writer.close();
  } catch (e) {
    await writer.abort().catch(() => {});
    throw e;
  }
  const reread = await handle.getFile();
  if (reread.size !== blob.size || (await digestBytes(await reread.arrayBuffer())) !== digest)
    throw Error('Could not verify the stored original. Try again.');
  return { digest, mime, size: blob.size };
}
export async function readPhoto(ref) {
  if (!ref || !hex.test(ref.digest)) throw Error('Invalid original photo reference.');
  const handle = await entry(await mediaRoot(), ref.digest);
  if (!handle) throw Error('The original photo is missing. Use a verified backup to recover it.');
  const file = await handle.getFile();
  if (file.size !== ref.size) throw Error('The original photo length does not match its record.');
  const bytes = await file.arrayBuffer();
  if ((await digestBytes(bytes)) !== ref.digest)
    throw Error('The stored original failed its checksum.');
  // Take an independent Blob so deletion/replacement cannot invalidate an export.
  return new Blob([bytes], { type: ref.mime });
}
export async function reconcilePhotos(referenced) {
  const dir = await mediaRoot();
  for await (const [name, handle] of dir.entries()) {
    if (handle.kind === 'file' && hex.test(name) && !referenced.has(name))
      await dir.removeEntry(name);
  }
}
