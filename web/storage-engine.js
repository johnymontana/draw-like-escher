import { catalog, commitChanges, installSchema, query, records } from './storage-graph.js';
import { digestBytes, reconcilePhotos } from './storage-media.js';
import { encodeChange,decodeRecord } from './storage-codec.js';
import {recoverable,recoverRecords} from './storage-recover.js';
import { migrateLegacy } from './storage-migrate.js';

let native, opened;
async function nativeQueries() {
  const response=await fetch('/data/library-queries.json');
  if(!response.ok)throw Error('The sketchbook queries could not be loaded. Reconnect or restore the offline course.');
  return response.json();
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
    await migrateLegacy(db,native);
  }
  await cleanMedia(db);
}
export async function dispatchStorage(db,command,args,id) {
  if(command==='recoverable') return recoverable(db);
  if(command==='recoverRecords') return recoverRecords(db,args.generation);
  if(opened!==db) {await open(db);opened=db;}
  const current=catalog(db);
  if(command==='view') return {generation:current.active,revision:current.revision};
  if(command==='records') {
    if(args.generation!==current.active||args.revision!==current.revision)return {conflict:true};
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
