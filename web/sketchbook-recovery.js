import { storageCommand } from './storage-broker.js';
import { graphTransaction } from './storage-client.js';
import { openLegacy, inspectLegacy } from './storage-legacy.js';
import { createBookArchive, toBase64, sha, validatePage } from './library-store.js';
import { inspectPhoto, validCorners } from './library-photo.js';
import { el, button, link } from './lesson-ui.js';

const draftFormat = 'drawing-studio.unfinished';
const readRequest = request => new Promise((resolve, reject) => {
  request.onsuccess = () => resolve(request.result);
  request.onerror = () => reject(request.error);
});

async function legacySnapshot(tables) {
  const db = await openLegacy();
  if (!db?.objectStoreNames.length) {
    db?.close();
    throw Error('There is no previous sketchbook to export on this origin.');
  }
  try {
    // One read-only transaction also sees a consistent book on an unfenced v2 origin.
    const tx = db.transaction(tables, 'readonly');
    const entries = await Promise.all(tables.map(async table => {
      const store = tx.objectStore(table);
      const [keys, values] = await Promise.all([readRequest(store.getAllKeys()), readRequest(store.getAll())]);
      return [table, keys.map((key, i) => [key, values[i]])];
    }));
    return Object.fromEntries(entries);
  } finally { db.close(); }
}

export async function exportLegacyBook() {
  const snapshot = await legacySnapshot(['pages','settings','originals']);
  for (const [key, page] of snapshot.pages) {
    if (key !== page?.id) throw Error('A previous page has a mismatched identifier. Its source has been kept.');
  }
  return createBookArchive({
    pages:snapshot.pages.map(([,page])=>page),
    settings:Object.fromEntries(snapshot.settings),
    photoKeys:snapshot.originals.map(([key])=>key),
    photos:snapshot.originals.map(([,photo])=>photo),
  });
}

function checkDraft(key,draft) {
  // Preserve edits that are deliberately incomplete. A loose sheet or empty caption is valid.
  if (typeof key !== 'string' || !draft?.page || !Number.isSafeInteger(draft.edit_version) || draft.edit_version < 1)
    throw Error('An unfinished drawing has an invalid edit version or identity.');
  const p=draft.page;
  if (key !== [p.lesson_id,p.version,p.exercise_id].join('/')) throw Error('The unfinished drawing does not match its exercise key.');
  validatePage({...p,framing:null});
  if (p.framing != null && (!draft.photo || !validCorners(p.framing))) throw Error('An unfinished drawing has invalid photo framing.');
}
export async function encodeDrafts(entries) {
  const drafts=[];
  for (const [key, draft] of entries) {
    try {
      checkDraft(key,draft);
      const { photo, ...data }=draft;
      let image=null;
      if (photo) {
        const {ext} = await inspectPhoto(photo);
        image={mime:ext==='png' ? 'image/png' : 'image/jpeg',size:photo.size,sha256:await sha(photo),data:toBase64(new Uint8Array(await photo.arrayBuffer()))};
      }
      drafts.push({key,draft:data,photo:image});
    } catch (e) { throw Error('Could not export draft '+String(key)+'. '+e.message); }
  }
  return {format:draftFormat,version:1,drafts};
}
export async function exportLegacyDrafts() {
  return encodeDrafts((await legacySnapshot(['drafts'])).drafts);
}
export async function inspectDrafts(file) {
  const data=JSON.parse(await file.text());
  if (data?.format!==draftFormat || data.version!==1 || !Array.isArray(data.drafts)) throw Error('Choose a supported .studio-drafts.json recovery file.');
  const ids=new Set(),keys=new Set(),rows=[];
  for (const entry of data.drafts) {
    const {key,draft,photo}=entry || {};
    if (!draft || Object.hasOwn(draft,'photo') || keys.has(key) || ids.has(draft.page?.id)) throw Error('Duplicate or invalid draft in recovery file.');
    let blob=null;
    if (photo!==null) {
      if (!photo || !['image/png','image/jpeg'].includes(photo.mime) || !Number.isSafeInteger(photo.size) || photo.size < 1 || photo.size>128*1024*1024 ||
          typeof photo.data!=='string' || photo.data.length!==4*Math.ceil(photo.size/3)) throw Error('Invalid recovery photo size or type.');
      const bytes=Uint8Array.fromBase64 ? Uint8Array.fromBase64(photo.data) : Uint8Array.from(atob(photo.data), c=>c.charCodeAt(0));
      blob=new Blob([bytes],{type:photo.mime});
      if (blob.size!==photo.size || await sha(blob)!==photo.sha256) throw Error('The recovery photo failed its checksum.');
      const {ext}=await inspectPhoto(blob);
      if ((ext==='png') !== (photo.mime==='image/png')) throw Error('The recovery photo type changed.');
    }
    const restored={...draft,photo:blob};
    checkDraft(key,restored);
    keys.add(key); ids.add(draft.page.id);
    rows.push([key,restored]);
  }
  return rows;
}
export async function restoreDrafts(rows) {
  return graphTransaction(['drafts','pages','state'],'readwrite', async (s) => {
    const existing=await s('drafts').getAll();
    const ids=new Set(existing.map((draft)=>draft.page.id));
    for (const [key,draft] of rows) {
      if (ids.has(draft.page.id) || await s('drafts').getKey(key) || await s('pages').getKey(draft.page.id) ||
          await s('state').getKey('deleted/'+draft.page.id))
        throw Error('This exercise, page or draft already exists or was deleted. Existing work was preserved.');
      s('drafts').put(draft,key);
    }
  });
}
function download(name,data) {
  const url=URL.createObjectURL(new Blob([JSON.stringify(data)],{type:'application/json'}));
  const a=el('a',{href:url,download:name});
  document.body.append(a);a.click();a.remove();
  setTimeout(()=>URL.revokeObjectURL(url),60000);
}
export async function showRecovery(ctx) {
  const status=el('p',{role:'status','aria-live':'polite'});
  const legacy=el('section',{},el('h2',{},'Previous browser sketchbook'));
  const form=el('section',{},el('h2',{},'Recover unfinished drawings'));
  const actions=el('div',{class:'learning-actions'});
  const controls=[];
  function action(label,fn) {
    const b=button(label,async()=>{
      controls.forEach((c)=>c.disabled=true);
      try { await fn(); }
      catch(e){status.textContent=e.message;}
      finally { controls.forEach((c)=>c.disabled=false); }
    });
    controls.push(b);return b;
  }
  ctx.root.replaceChildren(el('h1',{},'Sketchbook recovery'),status,
    el('p',{},'Keep this site’s data. Retry at the same studio address in the same browser profile. If no verified copy is readable, use an independent backup or retry when browser storage is available. Clearing site data removes its original photos.'),
    el('div',{class:'learning-actions'}, link(ctx,'Open current sketchbook','/sketchbook','button'),
      link(ctx,'Restore a completed-work backup','/sketchbook/backup','button'),
      link(ctx,'Continue with lessons','/catalog','button')),legacy,form);
  legacy.append(el('p',{},'The previous IndexedDB copy can contain work from before the move to Relate. It cannot include later OPFS saves.'),actions);
  const input=el('input',{type:'file',accept:'.json,application/json'});
  form.append(el('p',{},'On a supported browser, restore your completed-work backup first. Then choose the unfinished-drawings file. Its photos, frames and notes return to the original exercise as drafts. Existing drawings and drafts are protected.'),
    el('label',{},'Unfinished-drawings file ',input));
  const preview=el('div',{});form.append(preview);
  let sequence=0;
  input.onchange=async()=>{
    const selection=++sequence,file=input.files[0];preview.replaceChildren();status.textContent='';
    if(!file)return;
    try {
      const rows=await inspectDrafts(file);
      if(selection!==sequence||ctx.signal.aborted)return;
      const cancel=button('Cancel',()=>{sequence++;input.value='';preview.replaceChildren();status.textContent='Import cancelled.';});
      const add=action('Restore these drafts',async()=>{
        await restoreDrafts(rows);
        preview.replaceChildren();input.value='';
        status.textContent='Recovered '+rows.length+' unfinished drawing(s). Open Record drawing at the original exercise to continue.';
      });
      preview.replaceChildren(el('p',{},rows.length+' unfinished drawing(s), '+rows.filter(([,d])=>d.photo).length+' with a photo.'),add,cancel);
    } catch(e) {if(selection===sequence)status.textContent=e.message;}
  };
  const retained = el('section', {}, el('h2', {}, 'Verified Relate copies'));
  legacy.after(retained);
  const generationStatus = el('p', { role: 'status' }, 'Checking this browser for previously saved copies…');
  retained.append(generationStatus);
  // This independent probe cannot prevent a read-only legacy export if the worker fails.
  storageCommand('recoverable').then((copies) => {
    if (ctx.signal.aborted) return;
    generationStatus.textContent = copies.length
      ? 'Choose a verified copy to download its completed drawings and original photos. Later edits may belong to another revision.'
      : 'There are no independently verified Relate copies to export on this origin.';
    for (const copy of copies) {
      const label = (copy.active ? 'Current copy' : 'Retained copy') + ' · revision ' + copy.revision;
      retained.append(action('Download ' + label.toLowerCase(), async () => {
        const records = await storageCommand('recoverRecords', {generation:copy.generation});
        const archive = await createBookArchive({
          pages:records.pages,
          settings:records.settings,
          photos:[...records.media.values()],
          photoKeys:[...records.media.keys()],
        });
        download('recovered-revision-' + copy.revision + '.studio.json',archive);
        status.textContent = label + ' prepared for download.';
      }));
    }
  }).catch((e) => {
    if (!ctx.signal.aborted) generationStatus.textContent = 'Relate copies could not be read here. Keep this browser profile to retry. ' + e.message;
  });
  let db;
  try {
    db=await openLegacy();
    const report=await inspectLegacy(db);
    if(ctx.signal.aborted)return;
    if(!db || !db.objectStoreNames.length) { legacy.append(el('p',{},'No previous sketchbook is available at this address.'));return; }
    legacy.append(el('p',{},'Previous source revision '+report.revision+' · '+report.counts.pages+' saved drawing(s) · '+report.counts.drafts+' unfinished.'));
    actions.append(action('Export previous completed work',async()=>{
      download('previous-sketchbook.studio.json',await exportLegacyBook());
      status.textContent='Completed-work download prepared. Keep unfinished drawings separately.';
    }),action('Export previous unfinished drawings',async()=>{
      download('unfinished.studio-drafts.json',await exportLegacyDrafts());
      status.textContent='Unfinished-drawings download prepared.';
    }));
  } catch(e){legacy.append(el('p',{},'Previous sketchbook unavailable. '+e.message));}
  finally{db?.close();}
}
