"""Run legacy and candidate bytes at the same localhost origin, including unfinished drafts."""
import importlib.util
import json
import os
from pathlib import Path
import shutil
import tempfile
import time

here = Path(__file__).resolve().parent
sp = importlib.util.spec_from_file_location('legacy',here/'legacy-browser.py')
h=importlib.util.module_from_spec(sp);sp.loader.exec_module(h)
expected=json.loads((here/'legacy-manifests.json').read_text())
dist=h.ROOT/'dist/web'
with tempfile.TemporaryDirectory(prefix='studio-upgrade-') as temporary:
    root=Path(temporary)
    with h.browser(root/'profile') as (cmd, execute):
        for v in [1,2]:
            for kind in ['empty','draft','mixed','large']:
                assets=root/(str(v)+kind)
                assets.mkdir();h.release_assets(assets,v)
                with h.serve(assets) as site:
                    cmd('/url',{'url':site})
                    execute("const f=await import('./fixtures.js'); await f.populate(await import('./library-store.js'),arguments[0]);",kind)
                    # Keep the exact old adapter in an obsolete bundle to exercise an offline tab reopening.
                    shutil.copytree(assets,assets/'old',ignore=shutil.ignore_patterns('old'))
                    shutil.copytree(dist,assets,dirs_exist_ok=True)
                    # SimpleHTTPRequestHandler compares Last-Modified at one-second precision.
                    for file in assets.glob('*.js'): os.utime(file,(time.time()+3,time.time()+3))
                    (assets/'verify.html').write_text('<!doctype html><meta charset=utf-8><title>Upgrade</title>')
                    cmd('/url',{'url':site+'/verify.html'})
                    res=execute("""
                      const {storageCommand:c}=await import('./storage-broker.js'),f=await import('./fixtures.js');
                      const s=await c('view'), rows={};
                      for (const name of arguments[0]){
                        if(name==='state'){rows.state=s.revision?[['revision',s.revision]]:[];continue}
                        const response=await c('records',{...s,table:name});
                        rows[name]=response.rows;
                      }
                      let fenced=false;
                      try{await (await import('./old/library-store.js')).setSetting('late.save',true)}
                      catch(e){fenced=e.name==='VersionError'}
                      return {manifest:await f.manifest(rows),fenced};
                    """,list(expected[f'v{v}-{kind}']))
                    assert res['fenced'],res
                    assert res['manifest']==expected[f'v{v}-{kind}'],(kind,res['manifest'],expected[f'v{v}-{kind}'])
                    cmd('/url',{'url':site+'/verify.html'})
                    data=execute("const s=await import('./library-store.js');await s.setSetting('post-cutover',true);return [await s.getSetting('post-cutover'),(await indexedDB.databases())[0].version];")
                    assert data==[True,3],data
                    print('v'+str(v),kind,'same-origin legacy fence, canonical migration and durable follow-up save',flush=True)
