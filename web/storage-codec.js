import { readPhoto, stagePhoto } from './storage-media.js';

export async function encodeChange(change) {
  if (change.remove) return change;
  const { table, key, value } = change;
  if (table === 'originals') return { table, key, value: await stagePhoto(value, key) };
  if (table === 'drafts' && value.photo instanceof Blob) {
    const photoRef = await stagePhoto(value.photo);
    return {
      table,
      key,
      value: { ...value, photo: null, photoRef: { ...photoRef, originalType: value.photo.type } },
    };
  }
  return change;
}
export async function decodeRecord(table, value) {
  if (table === 'originals') return readPhoto(value);
  if (table === 'drafts' && value.photoRef) {
    const { photoRef, ...draft } = value;
    const blob = await readPhoto(photoRef);
    return { ...draft, photo: blob.slice(0, blob.size, photoRef.originalType ?? blob.type) };
  }
  return value;
}
