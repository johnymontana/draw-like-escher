"""Terminate a dedicated worker inside or after the complete restore transaction."""
import importlib.util
from pathlib import Path
import shutil
import tempfile
here=Path(__file__).resolve().parent
spec=importlib.util.spec_from_file_location('legacy',here/'legacy-browser.py')
h=importlib.util.module_from_spec(spec);spec.loader.exec_module(h)
with tempfile.TemporaryDirectory(prefix='studio-restore-') as tmp:
    root=Path(tmp)
    shutil.copytree(h.ROOT/'dist/web',root/'site')
    site=root/'site'
    (site/'blank.html').write_text('<!doctype html><title>Restore qualification</title>')
    (site/'interrupt.js').write_text("""
import init,{RelateDb} from './relate/relate.js';
import {dispatchStorage} from './storage-engine.js';
onmessage=async({data})=>{
 try{
  await init(); const db=await RelateDb.open('opfs://drawing-studio');
  const view=await dispatchStorage(db,'view',{},'view');
  const execute=db.execute.bind(db);
  function stop(){postMessage('kill');for(;;){}}
  // Only the disposable test connection is instrumented. Pause after the write so
  // terminating its worker really leaves an open transaction, not a JS rollback.
  db.execute=(s,p)=>{
    const r=execute(s,p);if(data==='during'&&s.includes('MERGE (r:StudioRecord'))stop();
    return r;
  };
  await dispatchStorage(db,'commit',{...view,replace:true,changes:[{table:'settings',key:'edition',value:[]},{table:'settings',key:'replacement',value:true}]},'replace-once');
  if(data==='after')postMessage('kill');
 }catch(e){postMessage(String(e))}
};
""")
    with h.browser(root/'profile') as (cmd,execute):
        for phase in ['during','after']:
            with h.serve(site) as origin:
                cmd('/url',{'url':origin+'/blank.html'})
                execute("const s=await import('./library-store.js');await s.setSetting('original','kept');")
                cmd('/url',{'url':origin+'/blank.html'})
                actual=execute("const w=new Worker('./interrupt.js',{type:'module'});return new Promise(ok=>{w.onmessage=e=>{w.terminate();ok(e.data)};w.onerror=e=>ok(e.message);w.postMessage(arguments[0])})",phase)
                assert actual=='kill',actual
                cmd('/url',{'url':origin+'/blank.html'})
                check=execute("const s=await import('./library-store.js');const c=await import('./storage-broker.js');for(let i=0;i<50;i++){try {return [await s.getSetting('original'),await s.getSetting('replacement'),await c.storageCommand('recoverable')]}catch(e){if(e.code!=='busy')throw e;await new Promise(ok=>setTimeout(ok,100))}}throw Error('Worker retained a lock after termination');")
                assert check[:2]==(['kept',None] if phase=='during' else [None,True]),check
                assert sum(r['active'] for r in check[2])==1
                if phase=='after':
                    prior=next(r for r in check[2] if not r['active'])
                    assert execute("const c=await import('./storage-broker.js');return (await c.storageCommand('recoverRecords',{generation:arguments[0]})).settings.original;",prior['generation'])=='kept'
                print(phase,check[:2],len(check[2]),'recoverable generations',flush=True)
