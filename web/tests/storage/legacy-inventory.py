"""Check detection, version handling, field equivalence and nonmutating reads."""
import importlib.util
import tempfile
from pathlib import Path
import json
import shutil
spec=importlib.util.spec_from_file_location('released',Path(__file__).with_name('legacy-browser.py'))
released=importlib.util.module_from_spec(spec)
spec.loader.exec_module(released)
expected=json.loads((released.FIXTURES/'legacy-manifests.json').read_text())
with tempfile.TemporaryDirectory(prefix='studio-inventory-') as temp:
    root=Path(temp)
    with released.browser(root/'profile') as (cmd,execute):
        for v in [1,2]:
            assets=root/str(v);assets.mkdir();released.release_assets(assets,v)
            shutil.copy(released.ROOT/'web/storage-legacy.js',assets)
            for kind in ['empty','draft','mixed','large']:
                with released.serve(assets) as url:
                    cmd('/url',{'url':url})
                    assert execute("const m=await import('./storage-legacy.js'); return await m.openLegacy()===null && (await indexedDB.databases()).length===0;")
                    result=execute("""
                        const t=await import('./fixtures.js'), m=await import('./storage-legacy.js');
                        await t.populate(await import('./library-store.js'),arguments[0]);
                        const db=await m.openLegacy();
                        try {
                          const inventory=await m.inspectLegacy(db), rows={};
                          for(const name of db.objectStoreNames){
                            rows[name]=[];
                            for await(const chunk of m.legacyBatches(db,name,17))rows[name].push(...chunk);
                          }
                          return {inventory, manifest:await t.manifest(rows)};
                        } finally {db.close()}
                    """,kind)
                    assert result['manifest']==expected[f'v{v}-{kind}']
                    assert result['inventory']['version']==v
                    print(v,kind,result['inventory']['counts'],flush=True)
            with released.serve(assets) as url:
                cmd('/url',{'url':url})
                assert execute("""
                    const r=indexedDB.open('drawing-studio.sketchbook',9);
                    const db=await new Promise(ok=>r.onsuccess=()=>ok(r.result));db.close();
                    try {await (await import('./storage-legacy.js')).openLegacy(); return false}
                    catch(e){return e.message.includes('newer') && (await indexedDB.databases())[0].version===9}
                """)
