"""Export from the released IndexedDB app with WASM unavailable, then restore on another origin."""
import importlib.util
from pathlib import Path
import os
import tempfile
import time

here = Path(__file__).resolve().parent
module = importlib.util.spec_from_file_location('legacy', here / 'legacy-browser.py')
browser = importlib.util.module_from_spec(module)
module.loader.exec_module(browser)
dist = browser.ROOT / 'dist/web'

def wait_for(execute, needle):
    for _ in range(200):
        if execute("return document.querySelector('main')?.innerText.includes(arguments[0]);", needle):
            return
        time.sleep(.05)
    raise AssertionError(execute("return document.querySelector('main')?.innerText"))

def open_recovery(cmd, execute, origin):
    cmd('/url', {'url': origin + '/index.html'})
    execute("history.pushState({},'', '/sketchbook/recovery');dispatchEvent(new PopStateEvent('popstate'));")
    wait_for(execute, 'Sketchbook recovery')

def click(execute, label):
    assert execute("const b=[...document.querySelectorAll('button')].find(b=>b.textContent===arguments[0]);if(b){b.click();return true;}",label), label

def choose(execute,data):
    execute("""
      const transfer=new DataTransfer();
      transfer.items.add(new File([JSON.stringify(arguments[0])], 'unfinished.studio-drafts.json',{type:'application/json'}));
      const input=document.querySelector('main input[type=file]');input.files=transfer.files;
      input.dispatchEvent(new Event('change'));
    """,data)

def install(directory):
    directory.mkdir()
    for file in dist.iterdir():
        (directory / file.name).symlink_to(file)

with tempfile.TemporaryDirectory(prefix='studio-rescue-', dir=os.environ.get('STUDIO_TEST_PROFILE_ROOT')) as temporary:
    root=Path(temporary)
    source=root/'source'
    target=root/'target'
    install(source)
    install(target)
    (source/'relate').unlink()
    (target/'sketchbook').mkdir()
    (target/'sketchbook/index.html').symlink_to(dist/'index.html')
    (target/'probe.html').write_text('<title>Recovery verification</title>')
    # Run only on the disposable profile after closing its regular writer.
    (target/'selector-test.js').write_text("""
        import init,{RelateDb} from './relate/relate.js';
        onmessage=async({data})=>{
          await init();const db=await RelateDb.open('opfs://drawing-studio');
          try {
            if(data==='remove'){
              const result=JSON.parse(db.execute("MATCH(c:StudioCatalog) DETACH DELETE c", '{}'));
              postMessage(result.error || 'removed');return;
            }
            const result=JSON.parse(db.execute("MATCH (c:StudioCatalog) SET c.active='missing-generation' RETURN c.active AS active",'{}'));
            postMessage(result.rows?.[0]?.active || result.error);
          } finally {db.free()}
        };
    """)
    # The quota rehearsal invokes the real migration preflight on a disposable graph.
    (source/'quota-worker.js').write_text("""
        import init,{RelateDb} from './relate/relate.js';
        import {installSchema} from './storage-graph.js';
        import {migrateLegacy} from './storage-migrate.js';
        onmessage=async()=>{
          await init();const db=await RelateDb.open('opfs://quota-test');
          try {
            const queries=await(await fetch('/data/library-queries.json')).json();
            installSchema(db,queries);
            Object.defineProperty(navigator.storage,'estimate',{value:async()=>({quota:1,usage:1})});
            await migrateLegacy(db,queries);postMessage('unexpected publication');
          } catch(e){postMessage(e.code || String(e))}
          finally {db.free()}
        };
    """)
    old=source/'old' 
    old.mkdir()
    browser.release_assets(old,2)
    with browser.browser(root/'profile') as (cmd,execute), browser.serve(source) as previous, browser.serve(target) as current:
        cmd('/url',{'url':previous+'/old/index.html'})
        execute("const f=await import('./fixtures.js');await f.populate(await import('./library-store.js'),'mixed');")
        frame=[[.12,.11],[.93,.11],[.93,.87],[.12,.87]]
        uuid=execute("const s=await import('./library-store.js');const [[key,d]]=await s.listDrafts();d.page.framing=arguments[0];await s.putDraft(key,d,2);return d.page.id;",frame)
        open_recovery(cmd,execute,previous)
        wait_for(execute,'300 saved drawing(s) · 1 unfinished')
        wait_for(execute,'Relate copies could not be read')
        execute("const create=URL.createObjectURL.bind(URL);URL.createObjectURL=b=>{window.downloaded=b;return create(b)};HTMLAnchorElement.prototype.click=function(){};")
        click(execute,'Export previous completed work')
        wait_for(execute,'Completed-work download prepared')
        book=execute("return JSON.parse(await window.downloaded.text());")
        assert len(book['pages'])==300 and len(book['media'])==1 and len(book['settings']['edition'])==3
        click(execute,'Export previous unfinished drawings')
        wait_for(execute,'Unfinished-drawings download prepared')
        drafts=execute("return JSON.parse(await window.downloaded.text());")
        row,=drafts['drafts']
        assert row['draft']['edit_version']==3 and row['draft']['page']['caption']=='Unfinished ellipse study'
        assert row['draft']['page']['framing']==frame and row['draft']['page']['id']==uuid
        assert len(row['photo']['sha256'])==64
        print('Unavailable WASM: 300 old drawings, shared photo, history, edition and unfinished draft exported.',flush=True)
        open_recovery(cmd,execute,current)
        wait_for(execute,'No previous sketchbook')
        execute("const s=await import('/library-store.js');const f=new File([JSON.stringify(arguments[0])],'restored.studio.json');await s.restoreBook(await s.inspectBook(f));",book)
        choose(execute,drafts)
        wait_for(execute,'1 unfinished drawing(s), 1 with a photo')
        click(execute,'Cancel')
        wait_for(execute,'Import cancelled')
        assert execute("return (await (await import('/library-store.js')).listDrafts()).length;")==0
        choose(execute,drafts)
        wait_for(execute,'Restore these drafts')
        click(execute,'Restore these drafts')
        wait_for(execute,'Recovered 1 unfinished')
        open_recovery(cmd,execute,current)
        verified=execute("""
            const s=await import('/library-store.js');
            const [[key,d]]=await s.listDrafts();return [key,d.edit_version,d.page.caption,d.page.framing,d.page.id,await s.sha(d.photo)];
        """)
        assert verified==[row['key'],3,'Unfinished ellipse study',frame,uuid,row['photo']['sha256']],verified
        choose(execute,drafts)
        wait_for(execute,'Restore these drafts')
        click(execute,'Restore these drafts')
        wait_for(execute,'Existing work was preserved')
        damaged={**drafts,'drafts':[{**row,'photo':{**row['photo'],'sha256':'0'*64}}]}
        choose(execute,damaged)
        wait_for(execute,'failed its checksum')
        open_recovery(cmd,execute,current)
        wait_for(execute,'Download current copy')
        execute("const create=URL.createObjectURL.bind(URL);URL.createObjectURL=b=>{window.downloaded=b;return create(b)};HTMLAnchorElement.prototype.click=function(){};")
        execute("document.querySelectorAll('main button').forEach(b=>{if(b.textContent.startsWith('Download current copy'))b.click()});")
        wait_for(execute,'prepared for download')
        assert execute("const book=JSON.parse(await window.downloaded.text());return [book.pages.length,Object.keys(book.media).length];")==[300,1]
        new_id=execute("""
          const s=await import('/library-store.js'),unit=(await(await fetch('/data/course.json')).json()).lessons[0];
          const page=s.newDrawing(unit,unit.steps[0],'301');page.caption='OPFS-only pressure study';
          return (await s.saveDrawing(null,page,null)).id;
        """)
        # Simulate unavailable writer coordination while preserving every file in the existing profile.
        cmd('/url',{'url':current+'/probe.html'})
        cmd('/goog/cdp/execute',{'cmd':'Network.setBypassServiceWorker','params':{'bypass':True}})
        failure=cmd('/goog/cdp/execute',{'cmd':'Page.addScriptToEvaluateOnNewDocument','params':{'source':"Object.defineProperty(navigator,'locks',{value:undefined})"}})
        open_recovery(cmd,execute,current)
        wait_for(execute,'Relate copies could not be read')
        assert execute("return !document.querySelector('main').innerText.includes('Download current copy');")
        cmd('/goog/cdp/execute',{'cmd':'Page.removeScriptToEvaluateOnNewDocument','params':{'identifier':failure['identifier']}})
        open_recovery(cmd,execute,current)
        assert execute("return (await (await import('/library-store.js')).getPage(arguments[0])).caption",new_id)=='OPFS-only pressure study'
        cmd('/url',{'url':current+'/probe.html'})
        assert execute("const w=new Worker('/selector-test.js',{type:'module'});return new Promise((ok,no)=>{w.onmessage=e=>{w.terminate();ok(e.data)};w.onerror=no;w.postMessage('damage')});")=='missing-generation'
        for scenario in ['invalid pointer', 'missing selector', 'unreadable marker']:
            if scenario == 'missing selector':
                cmd('/url',{'url':current+'/probe.html'})
                assert execute("const w=new Worker('/selector-test.js',{type:'module'});return new Promise((ok,no)=>{w.onmessage=e=>{w.terminate();ok(e.data)};w.onerror=no;w.postMessage('remove')});")=='removed'
            if scenario == 'unreadable marker':
                cmd('/url',{'url':current+'/probe.html'})
                execute("""
                    const dir=await navigator.storage.getDirectory();
                    const file=await dir.getFileHandle('drawing-studio-library.json');
                    const writer=await file.createWritable();
                    await writer.write('{');await writer.close();
                """)
            cmd('/url',{'url':current+'/sketchbook/'})
            wait_for(execute,'Sketchbook unavailable')
            assert execute("return document.querySelector('.storage-notice [role=status]').textContent.includes('could not be verified')")
            execute("document.querySelector('.storage-notice a').click()")
            wait_for(execute,'Download retained copy')
        execute("const create=URL.createObjectURL.bind(URL);URL.createObjectURL=b=>{window.downloaded=b;return create(b)};HTMLAnchorElement.prototype.click=function(){};")
        execute("[...document.querySelectorAll('main button')].find(b=>b.textContent.startsWith('Download retained copy')).click();")
        wait_for(execute,'prepared for download')
        assert execute("const book=JSON.parse(await window.downloaded.text());return book.pages.find(p=>p.id===arguments[0])?.caption;",new_id)=='OPFS-only pressure study'
        print('An OPFS-only save survived worker loss. Invalid pointer, missing selector, and malformed marker each opened recovery from Sketchbook and kept the new drawing.',flush=True)
        cmd('/url',{'url':previous+'/old/index.html'})
        assert execute("const s=await import('./library-store.js');return [(await s.listPages()).length,(await s.listDrafts()).length]")==[300,1]
        # Reconnect only the engine for this separate, space-constrained migration attempt.
        (source/'relate').symlink_to(dist/'relate')
        assert execute("const w=new Worker('/quota-worker.js',{type:'module'});return new Promise((ok,no)=>{w.onmessage=e=>{w.terminate();ok(e.data)};w.onerror=no;w.postMessage('try')});")=='quota'
        previous_report=execute("const l=await import('/storage-legacy.js');const db=await l.openLegacy();try{return await l.inspectLegacy(db)}finally{db.close()}")
        assert previous_report['version']==2 and previous_report['counts']['drafts']==1 and previous_report['counts']['pages']==300
        print('Low space rejected migration before fencing; the old source and photo draft remained available.',flush=True)
        print('Draft preview, cancellation, confirmed import, reload, digest check, duplicate protection, completed-work restore, and retained-copy export passed.',flush=True)
