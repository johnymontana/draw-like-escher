"""Test the actual old v1/v2 writer, including one started after a fresh install."""
import importlib.util
import os
from pathlib import Path
import shutil
import tempfile
spec = importlib.util.spec_from_file_location('released', Path(__file__).with_name('legacy-browser.py'))
released = importlib.util.module_from_spec(spec)
spec.loader.exec_module(released)

with tempfile.TemporaryDirectory(prefix='studio-fence-', dir=os.environ.get('STUDIO_TEST_PROFILE_ROOT')) as temp:
    root = Path(temp)
    with released.browser(root/'profile') as (cmd, execute):
        for version in [1, 2]:
            assets = root / str(version)
            assets.mkdir()
            released.release_assets(assets, version)
            shutil.copy(released.ROOT/'web/storage-legacy.js', assets)
            with released.serve(assets) as url:
                cmd('/url', {'url': url})
                assert execute("""
                  const legacy=await import('./library-store.js'), bridge=await import('./storage-legacy.js');
                  await legacy.setSetting('written','last acknowledged');
                  const closing=await bridge.openLegacy();
                  // Keep a real connection through the blocked event, as happens
                  // when the browser is still processing the previous transaction.
                  closing.onversionchange=()=>setTimeout(()=>closing.close(),150);
                  const handedOff=await bridge.fenceLegacy();
                  try {
                    const rows=[];
                    for await(const batch of bridge.legacyBatches(handedOff,'settings')) rows.push(...batch);
                    return handedOff.version===3 && rows.some(([key,v])=>key==='written' && v==='last acknowledged');
                  } finally { handedOff.close(); }
                """)
            with released.serve(assets) as url:
                cmd('/url', {'url': url})
                assert execute("""
                  const legacy=await import('./library-store.js'), bridge=await import('./storage-legacy.js');
                  await legacy.setSetting('written','before handoff');
                  const old=await bridge.openLegacy(); old.onversionchange=()=>{};
                  let busy;
                  try { await bridge.fenceLegacy(); } catch(e){ busy=e.code; }
                  old.close();
                  // The cancelled upgrade is aborted even after the blocking tab closes.
                  await legacy.setSetting('written','last acknowledged');
                  const fenced=await bridge.fenceLegacy();
                  const inventory=await bridge.inspectLegacy(fenced);
                  const values=[];
                  for await (const chunk of bridge.legacyBatches(fenced,'settings')) values.push(...chunk);
                  fenced.close();
                  let stale;
                  try{await legacy.setSetting('written','after handoff')}catch(e){stale=e.name;}
                  return busy==='busy' && stale==='VersionError' && inventory.version===3 &&
                    values.some(([k,v])=>k==='written'&&v==='last acknowledged');
                """)
            with released.serve(assets) as url:
                cmd('/url', {'url': url})
                assert execute("""
                  const bridge=await import('./storage-legacy.js'),old=await import('./library-store.js');
                  if(await bridge.openLegacy()!==null)return false;
                  if((await indexedDB.databases()).length)return false;
                  const fence=await bridge.fenceLegacy(); const empty=fence.objectStoreNames.length===0;
                  fence.close(); let stale;
                  try{await old.setSetting('new','old first launch')}catch(e){stale=e.name;}
                  return empty && stale==='VersionError' && (await indexedDB.databases())[0].version===3;
                """)
            print(f'v{version}: transient and persistent blockers, last acknowledged write, old writer refusal and fresh metadata-only fence passed')
