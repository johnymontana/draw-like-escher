"""Inject owner/IO failures in an isolated build; never accepts a supplied learner origin."""
import importlib.util
import os
from pathlib import Path
import shutil
import tempfile

here = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location('legacy',here/'legacy-browser.py')
h = importlib.util.module_from_spec(spec)
spec.loader.exec_module(h)

# All injection lives in a private test worker. The production handler still owns
# the full media/graph operation, including checksums, publication, and cleanup.
worker = """
import init,{RelateDb} from './relate/relate.js';
import {dispatchStorage} from './storage-engine.js';
onmessage=async({data:{operation,phase,page,photo,digest}})=>{
  let db;
  try {
    await init();db=await RelateDb.open('opfs://drawing-studio');
    const view=await dispatchStorage(db,'view',{},'inspect');
    const stop=()=>{postMessage({boundary:true});for(;;){}};
    const originalCommit=db.commit.bind(db);
    db.commit=()=>{if(phase==='before-commit')stop();const res=originalCommit();
      if(phase==='after-commit')stop();return res;};
    const originalWritable=FileSystemFileHandle.prototype.createWritable;
    FileSystemFileHandle.prototype.createWritable=async function(...args){
      const w=await originalWritable.apply(this,args);
      const write=w.write.bind(w),close=w.close.bind(w);
      w.write=async(...args)=>{if(phase==='quota')throw new DOMException('Synthetic storage full','QuotaExceededError');
        await write(...args);if(phase==='after-write')stop();};
      w.close=async()=>{await close();if(phase==='after-flush')stop();};return w;
    };
    const changes=operation==='draft'?[{table:'drafts',key:'test',value:{page,photo,edit_version:1}}]:[
      ...(photo?[{table:'originals',key:digest,value:photo}]:[]),
      {table:'pages',key:page.id,value:page}
    ];
    await dispatchStorage(db,'commit',{...view,changes},'disposable-operation');
    postMessage({unexpected:true});
  }catch(error){postMessage({error:error.name,detail:error.message});}
};
"""
with tempfile.TemporaryDirectory(prefix='studio-faults-',dir=os.environ.get('STUDIO_TEST_PROFILE_ROOT')) as temporary:
    root=Path(temporary);site=root/'site'
    shutil.copytree(h.ROOT/'dist/web',site)
    (site/'blank.html').write_text('<!doctype html><title>Storage test</title>')
    (site/'boundary.js').write_text(worker)
    with h.browser(root/'profile') as (cmd, execute):
        for operation in ['paper','photo','draft']:
            phases=['before-commit','after-commit']
            if operation!='paper':phases.extend(['after-write','after-flush','quota'])
            for phase in phases:
                with h.serve(site) as origin:
                    cmd('/url',{'url':origin+'/blank.html'})
                    execute("const s=await import('./library-store.js'); await s.setSetting('acknowledged','present');")
                    cmd('/url',{'url':origin+'/blank.html'})
                    result=execute("""
                        const [operation,phase]=arguments,s=await import('./library-store.js');
                        const unit=(await(await fetch('/data/course.json')).json()).lessons.find(l=>l.id==='mug');
                        const page=s.newDrawing(unit,unit.steps[0],'14');
                        const c=document.createElement('canvas');c.width=23;c.height=19;c.getContext('2d').fillRect(0,0,17,14);
                        const photo=operation==='paper'?null:await new Promise(ok=>c.toBlob(ok)),digest=photo&&await s.sha(photo);
                        if(operation==='photo')page.media={digest,relative_path:'media/'+digest+'.png'};
                        const w=new Worker('/boundary.js',{type:'module'});
                        const report=await new Promise(ok=>{w.onerror=e=>ok({error:e.message});w.onmessage=e=>ok(e.data);
                            w.postMessage({operation,phase,page,photo,digest});});
                        w.terminate();return {id:page.id,digest,report};
                    """,operation,phase)
                    report=result['report']
                    if phase=='quota':assert report.get('error')=='QuotaExceededError',report
                    else:assert report=={'boundary':True},report
                    cmd('/url',{'url':origin+'/blank.html'})
                    check=execute("""
                        const [op,id]=arguments,s=await import('./library-store.js');
                        for(let i=0;i<60;i++){
                          try {
                            const kept=await s.getSetting('acknowledged');
                            const rows=await s.listPages(),d=await s.getDraft('test');
                            const p=await s.getPage(id);
                            const blob=op==='draft'?d?.photo:p?.media?await s.getPhoto(p):null;
                            const root=await navigator.storage.getDirectory();
                            const dir=await root.getDirectoryHandle('drawing-studio-originals');
                            let files=0;for await(const _ of dir.keys())files++;
                            return {kept,drawings:rows.length,draft:!!d,hash:blob?await s.sha(blob):null,files};
                          }catch(e){if(e.code!=='busy')throw e;await new Promise(ok=>setTimeout(ok,60));}
                        }throw Error('Browser failed to reopen recoverable store');
                    """,operation,result['id'])
                    committed=phase=='after-commit'
                    assert check==dict(kept='present',drawings=int(committed and operation!='draft'),draft=committed and operation=='draft',hash=result['digest'] if committed else None,files=int(committed and operation!='paper')), (operation,phase,check)
                    print(operation,phase,'passed',flush=True)
