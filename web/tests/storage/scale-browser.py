"""Measure the released IndexedDB adapter and the built candidate on disposable local origins."""
import argparse
import contextlib
import functools
import gzip
import http.server
import importlib.util
import json
import math
import os
from pathlib import Path
import platform
import shutil
import statistics
import subprocess
import tempfile
import threading
import time

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location('legacy', HERE/'legacy-browser.py')
h = importlib.util.module_from_spec(spec)
spec.loader.exec_module(h)

class Handler(h.Handler):
    def do_GET(self):
        if self.path.split('?')[0] == '/sw.js':
            self.send_error(404)
            return
        if self.path.split('?')[0].endswith('.wasm') and self.server.hold:
            self.server.requested.set()
            self.server.release.wait(20)
        if self.path.split('?')[0].startswith('/lesson/'):
            self.path='/index.html'
        try: super().do_GET()
        except (BrokenPipeError,ConnectionResetError): pass  # A cold-launch probe closes after first paint.
    def end_headers(self):
        self.send_header('Cache-Control','no-store')
        super().end_headers()

@contextlib.contextmanager
def server(assets):
    with http.server.ThreadingHTTPServer(('127.0.0.1',0),functools.partial(Handler,directory=assets)) as host:
        host.requested=threading.Event()
        host.release=threading.Event()
        host.hold=False
        threading.Thread(target=host.serve_forever,daemon=True).start()
        try: yield host,'http://127.0.0.1:'+str(host.server_port)
        finally: host.release.set();host.shutdown()

def summary(data):
    return {'n':len(data),'median':round(statistics.median(data),1),'p95':round(sorted(data)[math.ceil(.95*len(data))-1],1)}

def public_release(assets, dist):
    shutil.copytree(dist,assets)
    names=subprocess.check_output(['git','ls-tree','--name-only',h.VERSIONS[2]+':web'],cwd=h.ROOT,text=True).splitlines()
    for name in names:
        if name.endswith(('.html','.css','.js')):
            (assets/name).write_bytes(subprocess.check_output(['git','show',h.VERSIONS[2]+':web/'+name],cwd=h.ROOT))
    h.release_assets(assets,2)
    (assets/'index.html').write_bytes(subprocess.check_output(['git','show',h.VERSIONS[2]+':web/index.html'],cwd=h.ROOT))
    (assets/'probe.html').write_text('<!doctype html><title>Storage timing</title>')
    shutil.copy(HERE/'scale-probes.js',assets)
    shutil.copy(HERE/'fixtures.js',assets)

def load_candidate(assets,dist): shutil.copytree(dist,assets,dirs_exist_ok=True)

READY = """
const end=performance.now()+14000;
while (!document.querySelector('main .drawing-prompt')?.textContent.trim()) {
  if(performance.now()>end)throw Error('First lesson prompt unavailable: '+document.body.innerText.slice(0,260));
  await new Promise(r=>setTimeout(r,10));
}
return document.querySelector('main .drawing-prompt').textContent;
"""
OBSERVER = """
window.firstLessonPaint = new Promise(resolve=>{
  const observe=new MutationObserver(()=>{
    if(document.querySelector('main .drawing-prompt')?.textContent.trim()) {
      observe.disconnect();requestAnimationFrame(()=>resolve(performance.now()));
    }
  });
  observe.observe(document,{childList:true,subtree:true});
});
"""
PROBE = "const s=await import('/library-store.js');const p=await import('/scale-probes.js');"
def navigate(cmd,site,path='/probe.html'): cmd('/url',{'url':site+path})

def cold(profile,site):
    lesson=[]; store=[]
    for _ in range(5):
        with h.browser(profile) as (cmd,ex):
            navigate(cmd,site)
            store.append(ex("const t=performance.now();const s=await import('/library-store.js');await s.getSetting('resume');return performance.now()-t"))
        with h.browser(profile) as (cmd,ex):
            cmd('/goog/cdp/execute',{'cmd':'Page.addScriptToEvaluateOnNewDocument','params':{'source':OBSERVER}})
            navigate(cmd,site,'/lesson/mug/first-draft')
            ex(READY)
            lesson.append(ex("return await firstLessonPaint"))
    return {'firstLessonMs':summary(lesson),'firstPrivateReadMs':summary(store)}

def storage_bytes(profile):
    total=0
    for base in ('IndexedDB','File System','WebStorage'):
        for file in (profile/'Default'/base).rglob('*'):
            try:
                if file.is_file():total+=file.stat().st_blocks*512
            except FileNotFoundError: pass
    return total

def chromium_memory(profile):
    # Sum proportional resident set across this browser and its process tree on Linux.
    proc=Path('/proc'); parents={}; browser=None
    for item in proc.glob('[0-9]*'):
        try:
            pid=int(item.name); parts=(item/'stat').read_text().rsplit(')',1)[1].split()
            parents[pid]=int(parts[1])
            args=(item/'cmdline').read_bytes().replace(b'\0',b' ').split()
            if os.fsencode('--user-data-dir='+str(profile)) in args and not any(a.startswith(b'--type=') for a in args):
                browser=pid
        except (FileNotFoundError,ProcessLookupError,PermissionError): pass
    if not browser:return 0
    ids={browser}
    while True:
        expanded=ids|{pid for pid,ppid in parents.items() if ppid in ids}
        if expanded==ids:break
        ids=expanded
    total=0
    for pid in ids:
        try:
            for line in (proc/str(pid)/'smaps_rollup').read_text().splitlines():
                if line.startswith('Pss:'):total+=int(line.split()[1])*1024;break
        except (FileNotFoundError,ProcessLookupError,PermissionError): pass
    return total

@contextlib.contextmanager
def profile_sample(profile):
    measurements={'peakDiskBytes':0,'peakBrowserPssBytes':0}
    stop=threading.Event()
    def collect():
        while True:
            measurements['peakDiskBytes']=max(measurements['peakDiskBytes'],storage_bytes(profile))
            measurements['peakBrowserPssBytes']=max(measurements['peakBrowserPssBytes'],chromium_memory(profile))
            if stop.wait(.15):break
    thread=threading.Thread(target=collect,daemon=True);thread.start()
    try:yield measurements
    finally:
        stop.set();thread.join()
        measurements['peakDiskBytes']=max(measurements['peakDiskBytes'],storage_bytes(profile))
        if not measurements['peakBrowserPssBytes']:
            raise RuntimeError('Linux process PSS sampling unavailable for the disposable Chromium instance.')

def measure(profile,site,kind):
    cold_times=cold(profile,site)
    with h.browser(profile) as (cmd,ex):
        navigate(cmd,site)
        with profile_sample(profile) as observed:
            operations=ex(PROBE+'return p.warm(s)')
            restore=ex(PROBE+'return p.restore(s,arguments[0])',kind)
        return cold_times|{k+'Ms':summary(operations[k]) for k in ('list','search','save')}|restore|observed|{
            'worstFrameMs':round(operations['worstFrame'],1),'sampledFrames':operations['frames'],
            'diskAfterBytes':storage_bytes(profile)}

def held(profile,site,host):
    with h.browser(profile) as (cmd,ex):
        host.hold=True
        try:
            navigate(cmd,site,'/')
            if not host.requested.wait(5):raise AssertionError('No engine request was held')
            text=ex(READY)
            assert len(text)>25 and not host.release.is_set(),text
            return text
        finally:host.release.set();host.hold=False

def run(kind,root,dist):
    assets=root/'assets'; public_release(assets,dist)
    seed=root/'seed';legacy=root/'legacy';candidate=root/'candidate'
    with server(assets) as (host,site):
        with h.browser(seed) as (cmd,ex):
            navigate(cmd,site)
            ex(PROBE+'return p.seed(s,arguments[0])',kind)
        # Both adapters receive a byte-identical closed profile at the same origin.
        shutil.copytree(seed,legacy);shutil.copytree(seed,candidate)
        print('Benchmarking IndexedDB',kind,flush=True)
        baseline=measure(legacy,site,kind)
        print('IndexedDB',kind,json.dumps(baseline),flush=True)
        load_candidate(assets,dist)
        print('Benchmarking OPFS',kind,flush=True)
        with h.browser(candidate) as (cmd,ex):
            navigate(cmd,site)
            before=storage_bytes(candidate)
            with profile_sample(candidate) as observed:
                migration=ex("const t=performance.now();const {storageCommand}=await import('/storage-broker.js');await storageCommand('view');return performance.now()-t;")
        migration={'migrationMs':migration,'beforeMigrationBytes':before,'afterMigrationBytes':storage_bytes(candidate),**observed}
        result=measure(candidate,site,kind)
        if kind=='photo-heavy':
            with h.browser(candidate) as (cmd,ex):
                navigate(cmd,site)
                with profile_sample(candidate) as observed:
                    near_limit=ex(PROBE+'return p.large(s)')
                result['nearLimit']=near_limit|observed
        if kind=='mixed':result['heldEnginePrompt']=held(root/'held',site,host)
        result['migration']=migration
        for k in ('listMs','searchMs','saveMs'):
            limit=max(250,1.5*baseline[k]['p95'])
            result[k]['budgetMs']=round(limit,1)
            result[k]['passed']=result[k]['p95']<=limit
        print('OPFS',kind,json.dumps(result),flush=True)
        return {'releasedIndexedDB':baseline,'candidateOPFS':result}

def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('--dist',type=Path,default=h.ROOT/'dist/web')
    p.add_argument('--output',type=Path)
    p.add_argument('--fixture',choices=['mixed','photo-heavy'],action='append')
    args=p.parse_args();dist=args.dist.resolve()
    wasm=(dist/'relate-runtime/relate_bg.wasm')
    if not wasm.exists():wasm=next(dist.glob('*/relate_bg.wasm'))
    info={'platform':platform.platform(),'browser':subprocess.check_output([os.getenv('CHROME_BIN','chromium'),'--version'],text=True).strip(),
          'wasmTransferLocalBytes':wasm.stat().st_size,'wasmDecodedBytes':wasm.stat().st_size,'wasmGzipBytes':len(gzip.compress(wasm.read_bytes()))}
    for kind in (args.fixture or ['mixed','photo-heavy']):
        with tempfile.TemporaryDirectory(prefix='studio-scale-',dir=os.getenv('STUDIO_TEST_PROFILE_ROOT')) as base:
            info[kind]=run(kind,Path(base),dist)
        if args.output:args.output.write_text(json.dumps(info,indent=2)+'\n')
    if not all(side['passed'] for kind in ('mixed','photo-heavy') if kind in info
               for name,side in info[kind]['candidateOPFS'].items() if name in ('listMs','searchMs','saveMs')):
        raise SystemExit('Interactive budget exceeded; inspect the individual timings.')
    print('All interactive budgets passed.')
if __name__=='__main__':main()
