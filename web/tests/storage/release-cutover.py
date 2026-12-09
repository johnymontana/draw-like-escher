"""Switch real, fingerprinted releases on one HTTPS origin with disposable sketchbooks."""
import base64
import contextlib
import hashlib
import http.server
import importlib.util
import json
import os
from pathlib import Path
import re
import ssl
import subprocess
import tempfile
import threading
import time
from urllib.parse import urlsplit

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location('released', HERE / 'legacy-browser.py')
h = importlib.util.module_from_spec(spec)
spec.loader.exec_module(h)
OLD = h.VERSIONS[2]
NODE_BUILD = "import {build} from './web/build.mjs'; console.log(await build(process.argv[1],process.argv[2]))"
PNG = 'iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAwMCAO+ip1sAAAAASUVORK5CYII='
ART = base64.b64decode(PNG)
FINGERPRINT = hashlib.sha256(ART).hexdigest()

def run(*args, **kwargs):
    return subprocess.run(args, check=True, cwd=h.ROOT, **kwargs)

def build_editions(root):
    old = root / 'released'
    old.mkdir()
    # Build the exact published source with its own builder and its original public inputs.
    archive = root / 'released.tar'
    with archive.open('wb') as output:
        run('git','archive',OLD,'web','content','qa/MATERIALS_KIT.md','crates/studio/assets',
            'crates/coach/rubrics','vercel.json',stdout=output)
    run('tar','xf',archive,'-C',old)
    run('node', (old/'web/build.mjs').resolve())
    editions = {'legacy': old / 'dist/web'}
    for mode in ('paused','enabled'):
        editions[mode] = root / mode
        run('node','--input-type=module','-e',NODE_BUILD,editions[mode],mode)
    return editions

AUDIT_WORKER = """
const calls=[];
function forbid(proto, method){
  proto[method]=function(){
    calls.push(method); throw Error('Unexpected IndexedDB learner write: '+method);
  };
}
for(const name of ['add','put','delete','clear']) forbid(IDBObjectStore.prototype,name);
for(const name of ['update','delete']) forbid(IDBCursor.prototype,name);
const transaction=IDBDatabase.prototype.transaction;
IDBDatabase.prototype.transaction=function(stores,mode,...rest){
  if(mode==='readwrite'){calls.push(mode); throw Error('Unexpected writable legacy transaction')}
  return transaction.call(this,stores,mode,...rest);
};
await import('/storage-worker.js');
const handle=self.onmessage;
self.onmessage=event=>{
  if(event.data.command==='audit') self.postMessage({id:event.data.id,value:calls});
  else handle(event);
};
self.postMessage({ready:true});
"""

class Handler(h.Handler):
    def log_request(self, code='-', size='-'):
        request_target = self.requestline.split(' ')[1]
        self.server.requests.append((self.command,request_target,self.headers.get('Referer')))

    def do_GET(self):
        route = urlsplit(self.path)
        published = self.server.edition
        self.directory = str(published)
        if route.path == '/_audit-worker.js':
            return self.fixture(AUDIT_WORKER,'text/javascript')
        if route.path == '/_rehearsal/control.js':
            return self.fixture('// Isolated service worker for the release observer.','text/javascript')
        if route.path in ('/_release.html','/_rehearsal/control.html'):
            return self.fixture('<!doctype html><title>Release verification</title>','text/html')
        if route.path.startswith('/_legacy/'):
            self.directory = str(self.server.editions['legacy'])
            self.path = route.path.removeprefix('/_legacy')
        elif route.path in ('/sketchbook','/sketchbook/page','/lesson/mug/first-draft','/desk'):
            self.path = '/index.html'
        super().do_GET()

    def fixture(self, value, mime):
        self.send_response(200)
        self.send_header('Content-Type',mime)
        self.end_headers()
        self.wfile.write(value.encode())

    def end_headers(self):
        pathname = urlsplit(self.path).path
        # The audit worker imports the intact release worker under the same worker policy.
        if pathname == '/_audit-worker.js':
            pathname = '/storage-worker.js'
        for rule in self.server.rules:
            if re.fullmatch(rule['source'], pathname):
                for header in rule['headers']:
                    self.send_header(header['key'],header['value'])
        # The rehearsal switches deployments with independent filesystem mtimes.
        self.send_header('Cache-Control','no-cache')
        super().end_headers()

    def send_head(self):
        if 'If-Modified-Since' in self.headers:
            del self.headers['If-Modified-Since']
        return super().send_head()

@contextlib.contextmanager
def https(root, editions):
    key, cert = root/'fixture.key', root/'fixture.crt'
    run('openssl','req','-x509','-newkey','rsa:2048','-nodes','-days','1','-subj','/CN=127.0.0.1',
        '-addext','subjectAltName=IP:127.0.0.1','-keyout',key,'-out',cert,stderr=subprocess.DEVNULL)
    pub=run('openssl','pkey','-in',key,'-pubout','-outform','DER',stdout=subprocess.PIPE).stdout
    pin=base64.b64encode(hashlib.sha256(pub).digest()).decode()
    ctx=ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
    ctx.load_cert_chain(cert,key)
    with http.server.ThreadingHTTPServer(('127.0.0.1',0),Handler) as server:
        server.socket=ctx.wrap_socket(server.socket,server_side=True)
        server.editions=editions
        server.requests=[]
        def switch(mode):
            server.edition=editions[mode]
            config=(root/'released' if mode=='legacy' else h.ROOT)/'vercel.json'
            server.rules=json.loads(config.read_text())['headers']
        switch('legacy')
        threading.Thread(target=server.serve_forever,daemon=True).start()
        try:
            yield 'https://127.0.0.1:'+str(server.server_port),pin,switch,server.requests
        finally:
            server.shutdown()

def manifest(directory):
    return json.loads((directory/'offline.json').read_text())

# Observe the root worker from a narrower registration. A page controlled by
# the previous root worker would itself prevent that worker from retiring.
CONTROL = '/_rehearsal/control.html'
WAIT_FOR_ACTIVATION = """
    const activated = async reg => {
        const worker = reg.installing || reg.waiting || reg.active;
        if (!worker) throw Error('No service worker registered for ' + reg.scope);
        if (!['activated', 'redundant'].includes(worker.state)) {
            await new Promise(resolve => worker.addEventListener('statechange', () => {
                if (['activated', 'redundant'].includes(worker.state)) resolve();
            }));
        }
        if (worker.state !== 'activated' || reg.active !== worker)
            throw Error('Service worker failed to take ownership of ' + reg.scope);
        return worker;
    };
"""
COURSE_STATUS = """
    const status = worker => new Promise((resolve, reject) => {
        const channel = new MessageChannel();
        const timer = setTimeout(() => {
            channel.port1.close();
            reject(Error('Timed out waiting for the service worker to identify its edition.'));
        }, 10000);
        channel.port1.onmessage = event => {
            clearTimeout(timer);
            channel.port1.close();
            resolve(event.data);
        };
        worker.postMessage('course-status', [channel.port2]);
    });
"""

def enter(cmd, execute, origin, directory, route):
    print('Loading', directory.name, urlsplit(route).path, flush=True)
    expected = manifest(directory)['version']
    cmd('/url', {'url': origin + CONTROL})
    execute(WAIT_FOR_ACTIVATION + """
        await activated(await navigator.serviceWorker.register('/_rehearsal/control.js'));
    """)
    # Navigate again so the active, more specific registration controls this page.
    cmd('/url', {'url': origin + CONTROL})
    result = execute(WAIT_FOR_ACTIVATION + COURSE_STATUS + """
        if (navigator.serviceWorker.controller?.scriptURL !== location.origin + '/_rehearsal/control.js')
            throw Error('Release observer is still controlled by the previous edition.');
        const reg = await navigator.serviceWorker.register('/sw.js');
        await reg.update();
        return status(await activated(reg));
    """)
    assert result.get('version') == expected, (expected, result)
    cmd('/url', {'url': origin + route})
    actual = execute(COURSE_STATUS + """
        const worker = navigator.serviceWorker.controller;
        if (worker?.scriptURL !== location.origin + '/sw.js')
            throw Error('Studio page opened without its course worker.');
        return status(worker);
    """)
    assert actual.get('version') == expected, (expected, actual)

def wait_text(execute, needle):
    for _ in range(120):
        body=execute("return document.querySelector('main')?.innerText || ''")
        if needle in body:
            return
        time.sleep(.1)
    raise AssertionError((needle,body))

def audit(cmd, execute, origin, fresh):
    # Use the same production worker entry point under access instrumentation.
    # The bare document owns no broker or Relate writer.
    cmd('/url',{'url':origin+'/_release.html'})
    result=execute("""
      const worker=new Worker('/_audit-worker.js',{type:'module'});
      await new Promise((ok,no)=>{worker.onmessage=({data})=>data.ready && ok();worker.onerror=e=>no(Error(e.message))});
      const request=(command,args={})=>new Promise((ok,no)=>{
        worker.onerror=e=>no(Error(e.message));
        worker.onmessage=({data})=>data.error?no(Error(data.error)):ok(data.value);
        worker.postMessage({id:crypto.randomUUID(),command,args});
      });
      try{
        const state=await request('view');
        const save=await request('commit',{...state,changes:[{table:'settings',key:'audit-setting',value:42}]});
        const now=await request('view');
        const receipt=await request('records',{...now,table:'settings',key:'audit-setting'});
        return [save.conflict || false,receipt.rows,await request('audit')];
      }finally{worker.terminate()}
    """)
    assert result==[False,[['audit-setting',42]],[]],result
    rows=execute("const d=await (await import('/storage-legacy.js')).openLegacy(); try{return [d.version,[...d.objectStoreNames]]}finally{d.close()}")
    assert rows[0]==3 and bool(rows[1])!=fresh,rows

SAVE = """
const store=await import('/library-store.js'), pack=await (await fetch('/data/course.json')).json();
const page=store.newDrawing(pack.lessons.find(l=>l.id==='mug'),null,'12');
page.caption='Private pencil curve';
const bytes=Uint8Array.from(atob(arguments[0]),c=>c.charCodeAt(0));
const saved=await store.saveDrawing(null,page,new Blob([bytes],{type:'image/png'}));
return [saved.id,saved.media.digest];
"""
READ = """
const store=await import('/library-store.js');
const page=await store.getPage(arguments[0]);
return [page.caption,await store.sha(await store.getPhoto(page)),await store.getSetting('released-setting')];
"""

def main():
    with tempfile.TemporaryDirectory(prefix='dle-tls-',dir=os.environ.get('STUDIO_TEST_PROFILE_ROOT')) as tmp:
        root=Path(tmp)
        editions=build_editions(root)
        ids={mode:manifest(d)['version'] for mode,d in editions.items()}
        assert len(set(ids.values()))==3
        print('HTTPS editions',ids,flush=True)
        with https(root,editions) as (origin,pin,switch,requests):
            args=['--ignore-certificate-errors-spki-list='+pin]
            for cohort in ('dormant','fresh'):
                profile=root/cohort
                if cohort=='dormant':
                    switch('legacy')
                    with h.browser(profile,args) as (cmd,execute):
                        enter(cmd,execute,origin,editions['legacy'],'/lesson/mug/first-draft')
                        execute("await (await import('/library-store.js')).setSetting('released-setting','pencil')")
                switch('paused')
                with h.browser(profile,args) as (cmd,execute):
                    enter(cmd,execute,origin,editions['paused'],'/lesson/mug/first-draft')
                    wait_text(execute,'Sketchbook setup is temporarily paused')
                    versions=execute("return (await indexedDB.databases()).map(db=>db.version)")
                    assert versions==([2] if cohort=='dormant' else []),versions
                switch('enabled')
                with h.browser(profile,args) as (cmd,execute):
                    # Activate the updated service worker first, then instrument the first storage open.
                    enter(cmd,execute,origin,editions['enabled'],'/_release.html')
                    audit(cmd,execute,origin,cohort=='fresh')
                    cmd('/url',{'url':origin+'/sketchbook'})
                    saved,digest=execute(SAVE,PNG)
                    assert digest==FINGERPRINT,digest
                    private_route='/sketchbook/page#drawing='+saved
                    cmd('/url',{'url':origin+private_route})
                    wait_text(execute,'Private pencil curve')
                    refused=execute("try{await (await import('/_legacy/library-store.js')).setSetting('late',true)}catch(e){return e.name}")
                    assert refused=='VersionError',refused
                    headers=execute("""
                      const worker=await fetch('/storage-worker.js'), wasm=await fetch('/relate/relate_bg.wasm'),page=await fetch('/desk');
                      return [worker.headers.get('Content-Security-Policy'),wasm.headers.get('Content-Type'),page.headers.get('Content-Security-Policy'),page.headers.get('Referrer-Policy')];
                    """)
                    assert "'wasm-unsafe-eval'" in headers[0] and 'application/wasm' in headers[1]
                    assert "'wasm-unsafe-eval'" not in headers[2] and headers[3]=='no-referrer'
                switch('paused')
                with h.browser(profile,args) as (cmd,execute):
                    enter(cmd,execute,origin,editions['paused'],private_route)
                    wait_text(execute,'Private pencil curve')
                    result=execute(READ,saved)
                    assert result==['Private pencil curve',FINGERPRINT,'pencil' if cohort=='dormant' else None],result
                    audit(cmd,execute,origin,cohort=='fresh')
                allowed = {'/', '/favicon.ico', '/sw.js', '/offline.json', '/sketchbook', '/desk',
                           '/lesson/mug/first-draft', '/sketchbook/page', '/_audit-worker.js', '/_release.html',
                           CONTROL, '/_rehearsal/control.js'}
                for edition in editions.values():
                    allowed.update(asset['url'] for asset in manifest(edition)['assets'])
                for method, path, referrer in requests:
                    assert method in ('GET', 'HEAD') and path.removeprefix('/_legacy') in allowed, (method, path)
                    for private_value in (saved, digest, 'Private%20pencil%20curve', 'drawing='):
                        assert private_value not in path and private_value not in (referrer or '')
                    if path.startswith('/sketchbook'):
                        assert not referrer, referrer
                print(cohort,'paused → enabled → paused: same-origin save, exact original, fence and zero legacy writes passed',flush=True)

if __name__=='__main__':
    main()
