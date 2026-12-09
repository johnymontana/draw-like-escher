import { catalog, commitChanges, createGeneration, installSchema, publish, query, records, transaction } from './storage-graph.js';
import { digestBytes, readPhoto, reconcilePhotos, stagePhoto } from './storage-media.js';
import { openLegacy } from './storage-legacy.js';

let native, opened;
async function nativeQueries() {
  const response=await fetch('/data/library-queries.json');
  if(!response.ok)throw Error('The sketchbook queries could not be loaded. Reconnect or restore the offline course.');
  return response.json();
}
export async function encodeChange(change) {
  if(change.remove)return change;
  const {table,key,value}=change;
  if(table==='originals')return {table,key,value:await stagePhoto(value,key)};
  if(table==='drafts' && value.photo instanceof Blob) {
    const photoRef=await stagePhoto(value.photo);
    return {table,key,value:{...value,photo:null,photoRef}};
  }
  return change;
}
export async function decodeRecord(table,value) {
  if(table==='originals')return readPhoto(value);
  if(table==='drafts' && value.photoRef) {
    const {photoRef,...draft}=value;
    return {...draft,photo:await readPhoto(photoRef)};
  }
  return value;
}
export async function cleanMedia(db) {
  const refs = new Set();
  for(const {payload,bucket} of query(db,"MATCH (r:StudioRecord) WHERE r.bucket IN ['originals','drafts'] RETURN r.bucket AS bucket,r.payload AS payload")){
    const data=JSON.parse(payload);
    if(bucket==='originals')refs.add(data.digest);
    else if(data.photoRef)refs.add(data.photoRef.digest);
  }
  await reconcilePhotos(refs);
}
async function open(db) {
  native ??= await nativeQueries();
  installSchema(db,native);
  const active=catalog(db);
  if(!active) {
    // Never infer an empty sketchbook if an existing source or a partial
    // destination is present. The migration path must validate it first.
    const old=await openLegacy();
    if(old)old.close();
    const [found]=query(db,'MATCH (n) RETURN count(n) AS total');
    if(old || found.total) throw Error('This existing sketchbook needs migration or recovery before saving.');
    transaction(db,()=>{const id=crypto.randomUUID();createGeneration(db,id);publish(db,id,0);});
  }
  await cleanMedia(db);
}
export async function dispatchStorage(db,command,args,id) {
  if(opened!==db) {await open(db);opened=db;}
  const current=catalog(db);
  if(command==='view') return {generation:current.active,revision:current.revision};
  if(command==='records') {
    if(args.generation!==current.active||args.revision!==current.revision)return {conflict:true};
    if(args.table==='state') return {rows:[['revision',current.revision]]};
    const source=records(db,current.active,args.table,args.key);
    const rows=[];
    for(const [key,value] of source)rows.push([key,args.keysOnly?null:await decodeRecord(args.table,value)]);
    return {rows};
  }
  if(command==='commit') {
    const changes=[];
    for(const change of args.changes)changes.push(await encodeChange(change));
    const signature=await digestBytes(new TextEncoder().encode(JSON.stringify({...args,changes})));
    const result=commitChanges(db,native,{...args,changes,signature,operation:id});
    if(!result.conflict && (args.replace || changes.some(c=>c.remove || c.table==='drafts' || c.table==='originals')))await cleanMedia(db);
    return result;
  }
  throw Error('Unknown sketchbook operation.');
}
