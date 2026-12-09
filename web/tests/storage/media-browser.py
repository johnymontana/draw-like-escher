"""Photo publication, loss between phases and byte-level reconciliation on real OPFS."""
import subprocess
import importlib.util
import struct
from pathlib import Path
import shutil
import tempfile


here=Path(__file__).parent
spec=importlib.util.spec_from_file_location('browser',here/'legacy-browser.py')
h=importlib.util.module_from_spec(spec);spec.loader.exec_module(h)
with tempfile.TemporaryDirectory(prefix='studio-media-') as tmp:
    root=Path(tmp)
    shutil.copy(h.ROOT/'web/storage-media.js',root)
    (root/'index.html').write_text('<!doctype html><title>Original image verification</title>')
    jpeg=subprocess.check_output(['cjpeg'],input=b'P6\n20 10\n255\n'+bytes([247,115,31])*200)
    # EXIF orientation 6 rotates the 20x10 encoded raster 90 degrees for display.
    tiff=b'II'+struct.pack('<HIH',42,8,1)+struct.pack('<HHIH',274,3,1,6)+bytes(6)
    exif=b'Exif\0\0'+tiff
    (root/'portrait.jpg').write_bytes(jpeg[:2]+bytes([255,225])+struct.pack('>H',len(exif)+2)+exif+jpeg[2:])
    (root/'worker.js').write_text("""
import {stagePhoto,readPhoto,reconcilePhotos,digestBytes,mediaLimit} from './storage-media.js';
onmessage=async()=>{
 try{
  const blob=await (await fetch('./portrait.jpg')).blob(),ref=await stagePhoto(blob),again=await stagePhoto(blob);
  const check=(v,s)=>{if(!v)throw Error(s)};
  const fails=async(fn)=>{try{await fn();return false}catch{return true}};
  check(ref.digest===again.digest && ref.size===blob.size,'dedup');
  const held=await readPhoto(ref), pic=await createImageBitmap(held,{imageOrientation:'from-image'});
  check(pic.width===10&&pic.height===20,'orientation');pic.close();
  const dir=await (await navigator.storage.getDirectory()).getDirectoryHandle('drawing-studio-originals');
  const incomplete='0'.repeat(64);await dir.getFileHandle(incomplete,{create:true});
  await reconcilePhotos(new Set([ref.digest]));
  check(await fails(()=>dir.getFileHandle(incomplete)), 'staging');
  check(await digestBytes(await (await readPhoto(ref)).arrayBuffer())===ref.digest, 'shared');
  const large=new Blob([blob,new Uint8Array(mediaLimit-blob.size)],{type:blob.type});
  const big=await stagePhoto(large);check(big.size===mediaLimit,'size');
  check(await fails(()=>stagePhoto(new Blob([large,'x']))),'oversized');
  check(await fails(()=>stagePhoto(new Blob(['bogus']))),'malformed');
  check(await fails(()=>stagePhoto(blob,incomplete)),'digest');
  const h=await dir.getFileHandle(ref.digest),writer=await h.createWritable();
  await writer.write('different');await writer.close();
  check(await fails(()=>readPhoto(ref)),'damage');
  await stagePhoto(blob);
  await reconcilePhotos(new Set([big.digest]));
  check(await fails(()=>readPhoto(ref)),'unreferenced');
  check(await digestBytes(await held.arrayBuffer())===ref.digest,'pinned export');
  postMessage({ok:true});
 }catch(e){postMessage({error:String(e),stack:e.stack})}
};
""")
    with h.serve(root) as origin,h.browser(root/'profile') as (cmd,execute):
        cmd('/url',{'url':origin})
        res=execute("const w=new Worker('./worker.js',{type:'module'});return new Promise((ok,no)=>{w.onmessage=e=>ok(e.data);w.onerror=e=>no(Error(e.message));w.postMessage(1)})")
        assert res=={'ok':True},res
        print('Verified EXIF portrait, dedup, pinned copies, maximum size, rejection, interruption cleanup and byte-level recovery.')
