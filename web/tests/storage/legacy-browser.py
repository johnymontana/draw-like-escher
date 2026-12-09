"""Read released adapter bytes from Git and exercise them on isolated Chromium origins."""
import argparse
import contextlib
import functools
import http.server
import json
import os
from pathlib import Path
import shutil
import socket
import subprocess
import tempfile
import time
from threading import Thread
from urllib.request import Request, urlopen

# Put disposable sketchbooks and browser profiles on the selected test volume. Do
# not override the browser's TMPDIR: Unix-domain socket names have a length limit.
if os.environ.get('STUDIO_TEST_PROFILE_ROOT'):
    tempfile.tempdir = os.environ['STUDIO_TEST_PROFILE_ROOT']

ROOT = Path(__file__).resolve().parents[3]
FIXTURES = Path(__file__).resolve().parent
VERSIONS = {1: '51cc964e57dd35949b2cf9b39e25fa31cec7a704', 2: '299955a5d2036bd3bfe297f61e62dcf90c35c05c'}
def release_assets(directory, version):
    for name in ['library-store.js', 'library-photo.js'] + (['library-validation.js'] if version == 2 else []):
        (directory/name).write_bytes(subprocess.check_output(['git','show',VERSIONS[version]+':web/'+name],cwd=ROOT))
    (directory/'index.html').write_text('<!doctype html><title>Disposable studio fixture</title>')
    shutil.copy(FIXTURES/'fixtures.js',directory)

class Handler(http.server.SimpleHTTPRequestHandler):
    def log_message(self,*unused): pass

@contextlib.contextmanager
def serve(directory):
    with http.server.ThreadingHTTPServer(('127.0.0.1',0),functools.partial(Handler,directory=directory)) as server:
        Thread(target=server.serve_forever,daemon=True).start()
        try: yield 'http://127.0.0.1:'+str(server.server_port)
        finally: server.shutdown()

@contextlib.contextmanager
def browser(profile, extra_args=()):
    with socket.socket() as sock:
        sock.bind(('127.0.0.1',0))
        port=sock.getsockname()[1]
    driver=subprocess.Popen([os.environ.get('CHROMEDRIVER','chromedriver'),'--port='+str(port)],stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
    def request(path, data=None, method=None):
        req=Request('http://127.0.0.1:'+str(port)+path, None if data is None else json.dumps(data).encode(),{'Content-Type':'application/json'},method=method)
        with urlopen(req,timeout=180) as reply: return json.load(reply)['value']
    session=None
    try:
        for _ in range(100):
            try: request('/status');break
            except OSError: time.sleep(.1)
        chrome=dict(binary=os.environ.get('CHROME_BIN',shutil.which('chromium') or '/usr/bin/google-chrome'),args=['--headless','--disable-dev-shm-usage','--disable-background-networking','--no-sandbox','--user-data-dir='+str(profile),*extra_args])
        session=request('/session',{'capabilities':{'alwaysMatch':{'browserName':'chrome','goog:chromeOptions':chrome}}})['sessionId']
        def cmd(path,body): return request('/session/'+session+path,body)
        cmd('/timeouts',{'script':150000})
        def execute(script,*args):
            response=cmd('/execute/async',dict(script='const done=arguments[arguments.length-1]; (async()=>{'+script+'})().then(value=>done({value}),err=>done({error:String(err),stack:err.stack}));',args=list(args)))
            if 'error' in response: raise ValueError(response)
            return response.get('value')
        yield cmd,execute
    finally:
        if session: request('/session/'+session,method='DELETE')
        driver.terminate();driver.wait(timeout=5)

READ = """
const db=await new Promise((ok,no)=>{const r=indexedDB.open('drawing-studio.sketchbook');r.onsuccess=()=>ok(r.result);r.onerror=()=>no(r.error)});
try {
  const tx=db.transaction([...db.objectStoreNames]);
  const read=r=>new Promise((ok,no)=>{r.onsuccess=()=>ok(r.result);r.onerror=()=>no(r.error)});
  return Object.fromEntries(await Promise.all([...db.objectStoreNames].map(async name=>{
    const s=tx.objectStore(name); const [keys,values]=await Promise.all([read(s.getAllKeys()),read(s.getAll())]);
    return [name,keys.map((key,i)=>[key,values[i]])];
  })));
} finally { db.close(); }
"""
def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--record',action='store_true')
    parser.add_argument('--large',action='store_true')
    args=parser.parse_args()
    path=FIXTURES/'legacy-manifests.json'
    expected=json.loads(path.read_text()) if path.exists() else {}
    result={}
    with tempfile.TemporaryDirectory(prefix='studio-contract-') as temp:
        root=Path(temp)
        with browser(root/'profile') as (cmd,execute):
            for ver in [1,2]:
                assets=root/str(ver);assets.mkdir();release_assets(assets,ver)
                for kind in ['empty','draft','mixed']+(['large'] if args.large else []):
                    with serve(assets) as origin:
                        cmd('/url',{'url':origin})
                        actual=execute("const f=await import('./fixtures.js'); await f.populate(await import('./library-store.js'),arguments[0]); return f.manifest(await (async()=>{"+READ+"})());",kind)
                        key=f'v{ver}-{kind}'
                        if not args.record:
                            changes=execute("return (await import('./fixtures.js')).differences(arguments[0],arguments[1])",expected[key],actual)
                            if changes:raise AssertionError(changes)
                        result[key]=actual;print(key,actual['pages']['count'],'pages',flush=True)
    if args.record:path.write_text(json.dumps(expected|result,indent=2,sort_keys=True)+'\n')
if __name__=='__main__': main()
