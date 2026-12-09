"""Interrupt the production copy before and after its atomic catalog publication."""
import importlib.util
from pathlib import Path
import json
import os
import shutil
import tempfile
import time
here=Path(__file__).parent
sp=importlib.util.spec_from_file_location('legacy',here/'legacy-browser.py')
h=importlib.util.module_from_spec(sp);sp.loader.exec_module(h)
with tempfile.TemporaryDirectory(prefix='studio-recovery-check-') as tmp:
    root=Path(tmp)
    with h.browser(root/'profile') as (cmd,execute):
        for phase in ['batch','verified','published','changed','missing']:
            assets=root/phase;assets.mkdir();h.release_assets(assets,2)
            with h.serve(assets) as origin:
                cmd('/url',{'url':origin})
                execute("await (await import('./fixtures.js')).populate(await import('./library-store.js'),'mixed')")
                shutil.copytree(h.ROOT/'dist/web',assets,dirs_exist_ok=True)
                for f in assets.glob('*.js'): os.utime(f,(time.time()+3,time.time()+3))
                (assets/'blank.html').write_text('<!doctype html><title>Crash fixture</title>')
                (assets/'cut.js').write_text("""
import init,{RelateDb} from './relate/relate.js';
import {installSchema,query} from './storage-graph.js';
import {migrateLegacy} from './storage-migrate.js';
onmessage=async({data:phase})=>{
  try{
    await init();const db=await RelateDb.open('opfs://drawing-studio');
    const native=await (await fetch('./data/library-queries.json')).json();
    installSchema(db,native);
    await migrateLegacy(db,native,async(event,table,n)=>{
      if(event===phase && (event!=='batch'||table==='pages'&&n===32)){
        postMessage('interrupt');await new Promise(()=>{});
      }
      if(phase==='changed' && event==='batch' && table==='pages' && n===32){
        query(db,'MATCH(a:Attempt) SET a.payload=$payload',{payload:'{}'});
        postMessage('interrupt');await new Promise(()=>{});
      }
      if(phase==='missing'&&event==='published'){
        query(db,'MATCH(c:StudioCatalog) DELETE c');postMessage('interrupt');await new Promise(()=>{});
      }
    });
  }catch(e){postMessage(String(e))}
}
""")
                cmd('/url',{'url':origin+'/blank.html'})
                interruption=execute("const w=new Worker('./cut.js',{type:'module'});return new Promise(ok=>{w.onmessage=e=>{w.terminate();ok(e.data)};w.postMessage(arguments[0])})",phase)
                assert interruption == 'interrupt', (phase, interruption)
                cmd('/url',{'url':origin+'/blank.html'})
                res=execute("""
                  try{
                    const s=await import('./library-store.js');
                    const count=(await s.listPages()).length,drafts=await s.listDrafts();
                    return {count,drafts:drafts.length};
                  }catch(e){return {error:e.message}}
                """)
                if phase in ['changed','missing']:
                    assert res.get('error'),(phase,res)
                else:
                    assert res==dict(count=300,drafts=1),(phase,res)
                print(phase,res,flush=True)
