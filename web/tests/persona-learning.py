"""Exercise the lessons, offline briefs, return practice, accessibility, and design workshops."""
import importlib.util
import os
from pathlib import Path
import socket
import subprocess
import tempfile
import time

here=Path(__file__).resolve().parent
spec=importlib.util.spec_from_file_location('webdriver',here/'storage/legacy-browser.py')
h=importlib.util.module_from_spec(spec)
spec.loader.exec_module(h)
def run(browser,site):
    call,aq=browser
    def js(script,*args):
        return call('/execute/sync',{'script':script,'args':list(args)})
    def wait(fn, seconds=15):
        deadline=time.monotonic()+seconds
        while time.monotonic()<deadline:
            if fn(): return True
            time.sleep(.08)
        raise AssertionError(js("return document.querySelector('dialog[open]')?.innerText || document.querySelector('main')?.innerText"))
    def nav(path):
        call('/url',{'url':site+path})
        wait(lambda:js("return !!document.querySelector('main h1') && !document.querySelector('main').hasAttribute('aria-busy')"))
    def click(label):
        assert js("const b=[...document.querySelectorAll('button, summary,a')].find(e=>e.getClientRects().length&&e.textContent.trim()===arguments[0]);if(b){b.click();return true}",label),label
    def keys(key):
        call('/actions',{'actions':[{'type':'key','id':'kb','actions':[{'type':'keyDown','value':key},{'type':'keyUp','value':key}]}]})
    def cmd(command,params):
        return call('/goog/cdp/execute',{'cmd':command,'params':params})
    def check(name,fn):
        assert fn(),name
        print('PASS',name,flush=True)
    nav('/lesson/mug/first-draft')
    click('For this exercise')
    check('Opening kit',lambda: 'A mug or the provided reference image' in js("return document.querySelector('main').innerText") and 'Craft knife' not in js("return document.querySelector('main').innerText"))
    click('Full studio kit')
    check('Full kit remains accessible',lambda:'Craft knife' in js("return document.querySelector('main').innerText"))
    click('Menu');click('Reading view');check('Menu reading uses actual exercise',lambda:'Divide the page' in js("return document.querySelector('dialog[aria-label=\"Reading view\"]').innerText"))
    keys('\ue00c');check('Menu focus restored',lambda:wait(lambda:js("return document.activeElement.id==='menu'")))
    click('Record drawing');wait(lambda:js("return !!document.querySelector('dialog.book-capture[open]')"));keys('\ue031');check('F1 reads current capture form',lambda:'Save drawing' in js("return document.querySelector('.reader-content').innerText"))
    keys('\ue00c');keys('\ue00c')
    nav('/lesson/marks/compare')
    for lesson,title in [('marks/compare','wider and darker'),('escher-pivot/predict','inside the circle')]:
     nav('/lesson/'+lesson)
     check('Withheld visible interpretation '+lesson,lambda:title not in js("return document.querySelector('main').innerText + document.querySelector('.learning-plate img').alt"))
     keys('\ue031');check('Withheld reading interpretation '+lesson,lambda:title not in js("return document.querySelector('.reader-content').innerText"));keys('\ue00c')
     click('Reveal interpretation');check('Revealed '+lesson,lambda:title in js("return document.querySelector('figcaption').textContent"))
    nav('/lesson/mug/see-table');check('Worked example has immediate caption',lambda:js("return document.querySelector('figcaption').innerText.length>20 && !document.querySelector('img[src*=\"question\"]')"))
    nav('/catalog')
    for term in ['mug','shading','negative space','zxzz']:
     js("const s=document.querySelector('[type=search]');s.value=arguments[0];s.dispatchEvent(new Event('input'))",term)
     check('Catalog search '+term,lambda:js("return !!document.querySelector('[data-lesson]')")== (term!='zxzz'))
    click('Clear search and filters')
    js("document.querySelector('[data-lesson=atlas-block]').focus()");keys('\ue007');wait(lambda: js("return location.pathname.startsWith('/lesson/atlas-block/')"));check('Focused Atlas launched',lambda:True)
    nav('/lesson/mug/first-draft')
    click('Make this my active study');time.sleep(.15);nav('/pinup/atlas-block')
    nav('/desk');check('Preview preserves active mug',lambda:'/lesson/mug/first-draft' in js("return document.querySelector('.desk-hero a.primary').href"))
    first=call('/window/new',{'type':'tab'})['handle']
    call('/window',{'handle':first})
    nav('/lesson/atlas-block')
    check('Second-tab preview leaves mug active',lambda:aq("return (await (await import('/library-store.js')).getSetting('resume')).lesson_id")== 'mug')
    click('Make this my active study')
    wait(lambda:aq("return (await (await import('/library-store.js')).getSetting('resume')).lesson_id")=='atlas-block')
    nav('/desk')
    check('Explicit Atlas resume survives reload',lambda:'/lesson/atlas-block/' in js("return document.querySelector('.desk-hero a.primary').href"))
    nav('/lesson/mug/first-draft')
    click('Make this my active study')
    wait(lambda:aq("return (await (await import('/library-store.js')).getSetting('resume')).lesson_id")=='mug')
    nav('/catalog/nature-return');check('Two visits labeled',lambda:'Two visits to the same subject' in js("return document.querySelector('.catalog-detail').innerText"))
    nav('/warmup');check('Five-minute print routine',lambda:'Print five-minute warm-up sheet' in js("return document.querySelector('main').innerText"))
    for id in ['escher-project','nature-project','maps-project','ui-project','atlas-block']:
     nav('/lesson/'+id);click('More')
     check('Correct brief '+id,lambda:js("const a=[...document.querySelectorAll('main a')].find(a=>a.textContent==='Open project brief');return a.href.endsWith('/brief.html') && !!a.getClientRects().length"))
    cmd('Emulation.setDeviceMetricsOverride',dict(width=390,height=844,deviceScaleFactor=1,mobile=True));nav('/lesson/mug/first-draft')
    check('Reference control visible at 390',lambda:js("return document.querySelector('.phone-reference').getBoundingClientRect().bottom < innerHeight"))
    click('View drawing reference');check('Reference focused',lambda:js("return document.activeElement.id==='exercise-reference'"))
    cmd('Emulation.setDeviceMetricsOverride',dict(width=320,height=844,deviceScaleFactor=1,mobile=True));nav('/catalog');js("document.documentElement.style.fontSize='200%'")
    check('Catalog at 320 and 200%',lambda:js("return document.documentElement.scrollWidth<=320 && document.querySelector('.catalog-launch button').getBoundingClientRect().right<=320"))

    cmd('Emulation.clearDeviceMetricsOverride',{})
    nav('/lesson/mug/first-draft')
    wait(lambda: js("return !!navigator.serviceWorker.controller"))
    click('Menu')
    click('Offline course')
    wait(lambda: 'Download full course' in js("return document.querySelector('dialog[open]').innerText"))
    click('Download full course')
    wait(lambda: 'full course is available offline' in js("return document.querySelector('dialog[open]').innerText"),90)
    keys('\ue00c')
    cmd('Network.enable',{})
    cmd('Network.emulateNetworkConditions',dict(offline=True,latency=0,downloadThroughput=0,uploadThroughput=0))
    for unit in ['escher-project','nature-project','maps-project','ui-project','atlas-block']:
     nav('/lesson/'+unit)
     click('More')
     brief=js("return [...document.querySelectorAll('a')].find(a=>a.textContent==='Open project brief').getAttribute('href')")
     opened=aq("const r=await fetch(arguments[0]),doc=new DOMParser().parseFromString(await r.text(),'text/html');return [r.ok,doc.querySelector('h1')?.textContent,doc.querySelectorAll('h2').length,doc.body.innerText || doc.body.textContent]",brief)
     check('Offline printable full brief '+unit, lambda:opened[0] and opened[1] and opened[2]>=2 and len(opened[3])>400)
    nav('/lesson/mug/see-table')
    click('More')
    check('Regular exercise has no project-only link',lambda:'Open project brief' not in js("return document.querySelector('main').innerText"))
    for unit, spoiler in [('marks/compare','wider and darker'),('escher-pivot/predict','inside the circle')]:
     nav('/lesson/'+unit)
     js("new MutationObserver((records,obs)=>{const frame=document.querySelector('iframe.learning-print-frame');if(frame){frame.contentWindow.print=()=>{};obs.disconnect()}}).observe(document.body,{childList:true})")
     click('More')
     click('Print exercise card')
     wait(lambda:js("return document.querySelector('iframe')?.contentDocument.querySelector('.print-exercise img')?.complete"))
     sheet=js("const doc=document.querySelector('iframe').contentDocument;return [doc.body.textContent,doc.querySelector('img').alt,doc.querySelector('img').src]")
     check('Prediction print does not give the answer '+unit,lambda:spoiler not in (sheet[0]+sheet[1]).lower() and 'question' in sheet[2])
    cmd('Network.emulateNetworkConditions',dict(offline=False,latency=0,downloadThroughput=-1,uploadThroughput=-1))
    nav('/lesson/mug/first-draft')
    if js("return document.querySelector('main').innerText.includes('Make this my active study')"):click('Make this my active study')
    def finish():
     select="const e=document.querySelector('main select');e.value=e.options[e.options.length-2].value;e.dispatchEvent(new Event('change'));"
     js(select)
     wait(lambda: 'Finish lesson' in js("return document.querySelector('main').innerText"))
     click('Finish lesson')
     wait(lambda:js("return !!document.querySelector('.learning-pinup')"))
    finish()
    click('Choose a study direction')
    click('Two shapes, one edge')
    wait(lambda:js("return location.pathname.includes('/lesson/escher-edge/')"))
    finish()
    next_title=js("return document.querySelector('.next-study h2').textContent.replace('Next study · ','')")
    nav('/desk')
    check('Pin-up and desk recommend the same study',lambda:js("return document.querySelector('.desk-hero h2').textContent")==next_title)
    nav('/catalog')
    check('Catalog preserves Escher next study',lambda:js("return [...document.querySelectorAll('[data-lesson]')].some(b=>b.dataset.lesson.startsWith('escher-') && b.textContent.includes('Suggested next') && b.textContent.startsWith(arguments[0]))",next_title))
    nav('/lesson/nature-observe')
    nav('/desk')
    check('Preview retains prior finished place',lambda:js("return document.querySelector('.desk-hero h2').textContent")==next_title)
    nav('/catalog/nature-observe')
    js("document.querySelector('.catalog-launch button').click()")
    wait(lambda:js("return location.pathname.startsWith('/lesson/nature-observe/')"))
    check('Explicit catalog study switches branch',lambda:aq("return (await import('/library-store.js')).getSetting('studyBranch')")=='nature')
    aq("const s=await import('/library-store.js'),today=(await import('/lesson-ui.js')).localDay();const finishes=await s.getSetting('finishes');await s.setSetting('finishes',{...finishes,mug:today-2});")
    nav('/desk')
    check('Late invitation visible outside disclosures',lambda:js("return !![...document.querySelectorAll('.practice-option')].find(el=>!el.closest('details')&&el.querySelector('h2')?.textContent.startsWith('Return to'))"))
    prompt=js("return document.querySelector('article.practice-option > p').textContent")
    check('Return practice uses authored transfer',lambda:prompt==aq("return (await(await fetch('/data/course.json')).json()).lessons.find(l=>l.id==='mug').transfer.prompt"))
    click('Skip this invitation')
    wait(lambda: not js("return !!document.querySelector('article.practice-option > h2')"))
    aq("const s=await import('/library-store.js'),today=(await import('/lesson-ui.js')).localDay();await s.setSetting('skippedReturns',{mug:today-2});await s.setSetting('finishes',{mug:today-4});")
    nav('/desk')
    check('Next milestone offers practice again',lambda:js("return !!document.querySelector('article.practice-option > h2')"))

    def place(label,x,y):
     js("""const grid=document.querySelector('svg[aria-label^="'+arguments[0]+'"]');
     const p = new DOMPoint(arguments[1],arguments[2]).matrixTransform(grid.getScreenCTM());
     grid.dispatchEvent(new PointerEvent('pointerdown',{bubbles:true,clientX:p.x,clientY:p.y}));""",label,x,y)
    def textbody():return js("return document.querySelector('main').innerText")
    def choose(label,value):
     js("""const c=[...document.querySelectorAll('label')].find(l=>l.textContent.includes(arguments[0])).querySelector('select');
     c.value=arguments[1];c.dispatchEvent(new Event('change'));""",label,value)
    def fill(selector,value):
     js("const e=document.querySelector(arguments[0]); e.value=arguments[1];e.dispatchEvent(new Event('input',{bubbles:true}));",selector,value)
    nav('/bench/tile');click('New outline')
    for p in [(0,0),(8,0),(8,8),(0,8),(0,0)]:place('Outline grid',*p)
    check('Closed square seam',lambda:'Every edge of the center tile meets its neighbor.' in textbody())
    click('Undo point');check('Implicit square seam',lambda:'Every edge of the center tile meets its neighbor.' in textbody())
    click('Keep this construction');wait(lambda:'Open construction 1' in textbody())
    click('New outline')
    for p in [(0,0),(8,8)]:place('Outline grid',*p)
    check('Incomplete outline',lambda:'three distinct corners' in textbody())
    for p in [(0,8),(8,0)]:place('Outline grid',*p)
    check('Self intersection',lambda:'crosses or retraces itself' in textbody())
    click('Example tile');click('Quarter-turn');click('Enlarge repeat');click('Keep this construction');wait(lambda:'Open construction 2' in textbody())
    nav('/desk');nav('/bench/tile');check('Draft + alternatives after leaving',lambda:js("return document.querySelector('[aria-pressed=true]').textContent==='Quarter-turn'") and 'Open construction 2' in textbody())
    js("document.querySelector('svg[aria-label^=\"Outline grid\"]').focus()");keys('\ue014');keys('\ue007');click('Undo point')
    nav('/bench/terrain');click('Record path');wait(lambda:'Unmarked path.' in textbody());click('Check crossings')
    check('Contours and spot heights distinct',lambda:'0 of 10 contour crossings and 0 of 1 spot heights' in textbody())
    click('Record path');wait(lambda:'Model study. No learner marks.' in textbody())
    click('West to east');place('Contour plan',110,218);click('Record path');wait(lambda:'Partial survey' in textbody())
    for x in [230,350,440,495,515,535,560,590,630,670]:place('Contour plan',x,218)
    click('Check crossings');click('Record path');wait(lambda:'Complete survey' in textbody());nav('/bench/terrain');check('Preserved all survey attempts',lambda:all(s in textbody() for s in ['Model study','Unmarked path','Partial survey','Complete survey','spot height 145 m']))
    nav('/lesson/mug/first-draft')
    res=aq("""const store=await import('/library-store.js'), pack=await fetch('/data/course.json').then(r=>r.json());
    const unit=pack.lessons[0], ids=[];for(const title of ['Front','Choice','Accepted','Repair']){
    const p=store.newDrawing(unit,unit.steps[0],'1');p.caption=title;await store.saveDrawing(null,p,null,null);ids.push(p.id);}
    await store.setEdition(ids);await store.setSetting('flows',[ids.slice(0,3)]);await store.setSetting('readerNotes',{[ids[0]]:['Legacy unassigned']});return ids;""")
    assert isinstance(res,list),res
    page_id=res[0]
    nav('/sketchbook/page#drawing='+page_id)
    def activate(label):
        assert js("const b=[...document.querySelectorAll('main button')].find(b=>b.textContent===arguments[0]);if(b){b.focus();return true}",label)
        keys('\ue007')
    activate('Answer the check')
    check('Check editor focuses its answer field',lambda:wait(lambda:js("return document.activeElement.matches('.book-check select')")))
    activate('Cancel')
    check('Cancelling returns to check action',lambda:wait(lambda:js("return document.activeElement.textContent==='Answer the check'")))
    activate('Answer the check')
    js("const e=document.querySelectorAll('.book-check select')[1];e.value='uncertain';e.dispatchEvent(new Event('change'))")
    activate('Keep answer')
    check('Saved check receives keyboard focus',lambda:wait(lambda:js("return document.activeElement.matches('.book-check h2')")))
    nav('/sketchbook/portfolio')
    js("const b=[...document.querySelectorAll('[data-edition-page]')].find(r=>r.dataset.editionPage===arguments[0]).querySelector('button:last-child');b.focus()",page_id)
    keys('\ue007')
    check('Removing focuses the same available drawing',lambda:wait(lambda:js("return document.activeElement.dataset.availablePage===arguments[0]",page_id)))
    keys('\ue007')
    check('Adding focuses the updated portfolio row',lambda:wait(lambda:js("return document.activeElement.closest('[data-edition-page]')?.dataset.editionPage===arguments[0]",page_id)))
    aq("await (await import('/library-store.js')).setEdition(arguments[0]);",res)
    nav('/bench/paper')
    for i,task in enumerate(['Find an observation','Repair its location']):
     if i:aq("const lib=await import('/library-store.js');const ids=await lib.getEdition();await lib.setEdition([ids[0],ids[2],ids[1],ids[3]]);return true");nav('/bench/paper')
     fill('input[placeholder="Find the saved observation"]',task);click('Start a new reader trial');wait(lambda:js("const chosen=[...document.querySelectorAll('select')].find(s=>s.selectedOptions[0]?.textContent===arguments[0]);return !!chosen && !!document.querySelector('textarea')",task))
     fill('textarea','Observed first action '+str(i));click('Keep reader note');wait(lambda:'Observed first action '+str(i) in textbody())
     click('Show card to reader');wait(lambda:'Reader view' in textbody());check('Reader privacy for '+task,lambda:task in textbody() and 'Legacy unassigned' not in textbody() and 'Observed first action' not in textbody())
     call('/refresh',{});wait(lambda:'Reader view' in textbody());check('Reader mode after reload',lambda:'Observed first action' not in textbody())
     click('Facilitator controls')
     click('Export cut cards');wait(lambda:js("return document.querySelector('iframe')?.contentDocument?.querySelector('.grid')!=null") and '/bench/print/cards' in js('return location.pathname'))
     wait(lambda:js("return [...(document.querySelector('iframe')?.contentDocument?.querySelectorAll('.card')||[])].length===4"))
     check('Printed task and facilitator separation',lambda:js("const d=document.querySelector('iframe').contentDocument;return d.body.innerText.includes(arguments[0]) && !d.querySelector('.grid').innerText.includes('Facilitator')",task))
     nav('/bench/paper')
    check('Two trials with common starting card',lambda:aq("const {getSetting}=await import('/library-store.js');const r=await getSetting('readerTrials');return r.length===2 && r[0].cards[0]===r[1].cards[0] && r[0].cards[1]!==r[1].cards[1] && r[0].notes[0]!==r[1].notes[0]"))

if __name__ == '__main__':
    with socket.socket() as probe:
        probe.bind(('127.0.0.1',0))
        port=probe.getsockname()[1]
    server=subprocess.Popen(['node','web/serve.mjs'],cwd=h.ROOT,env={**os.environ,'PORT':str(port)},stdout=subprocess.DEVNULL)
    try:
        with tempfile.TemporaryDirectory(prefix='studio-personas-',dir=os.environ.get('STUDIO_TEST_PROFILE_ROOT')) as temp:
            with h.browser(Path(temp)/'profile') as browser:
                run(browser,'http://127.0.0.1:'+str(port))
    finally:
        server.terminate()
        server.wait()
