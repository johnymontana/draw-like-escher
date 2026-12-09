"""Interrupt a real migration, export under the paused release, then resume at the same origin."""
import importlib.util
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import time

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location('legacy', HERE / 'legacy-browser.py')
h = importlib.util.module_from_spec(spec)
spec.loader.exec_module(h)

CUT_WORKER = """
import init, {RelateDb} from './relate/relate.js';
import {installSchema} from './storage-graph.js';
import {migrateLegacy} from './storage-migrate.js';
onmessage = async () => {
  try {
    await init();
    const db = await RelateDb.open('opfs://drawing-studio');
    const native = await (await fetch('./data/library-queries.json')).json();
    installSchema(db,native);
    await migrateLegacy(db,native,async (event,table,count) => {
      if (event === 'batch' && table === 'pages' && count === 32) {
        postMessage('cut');
        await new Promise(() => {});
      }
    });
  } catch(e) { postMessage(e.message); }
};
"""
# Compare all portable metadata and bytes, including settings, date/order, shared
# frames, a draft's edit_version, and its independent source image.
EXPORT_HASHES = """
const tools = await import('./fixtures.js');
function canonical(value) {
  if (Array.isArray(value)) return value.map(canonical);
  if (value && typeof value === 'object')
    return Object.fromEntries(Object.keys(value).sort().map(key=>[key,canonical(value[key])]));
  return value;
}
async function signature(book,drafts) {
  book.pages.sort((a,b)=>a.id.localeCompare(b.id));
  const hash=async data=>tools.sha(new TextEncoder().encode(JSON.stringify(canonical(data))));
  return { pages:book.pages.length, originals:Object.keys(book.media).length, drafts:drafts.drafts.length,
    book:await hash(book), draft:await hash(drafts) };
}
"""
RECOVER = EXPORT_HASHES + """
const r=await import('./sketchbook-recovery.js');
return signature(await r.exportLegacyBook(),await r.exportLegacyDrafts());
"""
ACTIVE = EXPORT_HASHES + """
const s=await import('./library-store.js');
const r=await import('./sketchbook-recovery.js');
return signature(await s.exportBook({completedOnly:true}),await r.encodeDrafts(await s.listDrafts()));
"""

def build(directory, mode):
    subprocess.run([
        'node', '--input-type=module', '-e',
        "import {build} from './web/build.mjs'; console.log(await build(process.argv[1],process.argv[2]));",
        str(directory), mode
    ], cwd=h.ROOT, check=True)

def serve_build(source, assets, cmd, origin, generation):
    shutil.copytree(source, assets, dirs_exist_ok=True)
    # The release modules and candidate modules share URLs. This localhost server
    # validates cached static assets at one-second Last-Modified granularity.
    modified = time.time() + 5 + generation
    for file in assets.glob('*.js'):
        os.utime(file, (modified, modified))
    cmd('/url', {'url': origin + '/probe.html?release=' + str(generation)})

def main():
    with tempfile.TemporaryDirectory(prefix='studio-pause-', dir=os.getenv('STUDIO_TEST_PROFILE_ROOT')) as temp:
        root = Path(temp)
        enabled, paused = root / 'enabled', root / 'paused'
        build(enabled, 'enabled')
        build(paused, 'paused')
        assets = root / 'site'
        assets.mkdir()
        h.release_assets(assets, 2)
        (assets / 'probe.html').write_text('<!doctype html><title>Disposable pause rehearsal</title>')
        (assets / 'cut.js').write_text(CUT_WORKER)
        with h.serve(assets) as origin, h.browser(root / 'profile') as (cmd, execute):
            cmd('/url', {'url': origin})
            execute("await (await import('./fixtures.js')).populate(await import('./library-store.js'),'mixed')")
            serve_build(enabled, assets, cmd, origin, 1)
            baseline = execute(RECOVER)
            assert (baseline['pages'], baseline['originals'], baseline['drafts']) == (300,1,1)
            phase = execute("""
              const worker=new Worker('./cut.js',{type:'module'});
              return new Promise(resolve=>{
                worker.onmessage=e=>{worker.terminate();resolve(e.data);};
                worker.postMessage('begin');
              });
            """)
            assert phase == 'cut', phase
            serve_build(paused, assets, cmd, origin, 2)
            status = execute("""
              try {await (await import('./library-store.js')).listPages();return 'active';}
              catch(e) {return e.code;}
            """)
            assert status == 'paused', status
            assert execute(RECOVER) == baseline, 'Paused legacy archive or draft changed'
            serve_build(enabled, assets, cmd, origin, 3)
            assert execute(ACTIVE) == baseline, 'Resumed catalog diverged from the original source'
            print('Interrupted at 32 of 300 pages; paused export and re-enabled published book matched original archive and draft hashes.')

if __name__ == '__main__':
    main()
