"""Run the Linux web release qualifications against disposable browser and native sketchbooks."""
import argparse
from contextlib import contextmanager
import hashlib
import json
import os
from pathlib import Path
import platform
import shutil
import socket
import subprocess
import sys
import tempfile
import time
from urllib.request import urlopen

ROOT = Path(__file__).resolve().parents[3]
HERE = Path(__file__).resolve().parent
GROUPS = ('migration', 'journeys', 'exchange', 'browsers', 'benchmark')

def output(*command):
    return subprocess.check_output(command,cwd=ROOT,text=True,stderr=subprocess.STDOUT).strip()

@contextmanager
def server(env):
    with socket.socket() as probe:
        probe.bind(('127.0.0.1',0))
        port = probe.getsockname()[1]
    site = 'http://127.0.0.1:' + str(port)
    process = subprocess.Popen(['node','web/serve.mjs'],cwd=ROOT,env={**env,'PORT':str(port)},stdout=subprocess.DEVNULL)
    try:
        for _ in range(100):
            if process.poll() is not None:
                raise RuntimeError('The release server exited before serving the candidate.')
            try:
                with urlopen(site + '/offline.json', timeout=2):
                    break
            except OSError:
                time.sleep(.1)
        else:
            raise RuntimeError('The release server did not answer.')
        yield site
    finally:
        process.terminate()
        process.wait()

def qualify(groups, report_dir, work):
    env = os.environ.copy()
    # A short disk-backed directory keeps Chromium's Unix socket paths within bounds.
    env['STUDIO_TEST_PROFILE_ROOT'] = str(work)
    env.setdefault('CHROME_BIN', shutil.which('google-chrome') or shutil.which('chromium') or 'chromium')
    env['PYTHONUNBUFFERED'] = '1'
    # Python's temp selection is independent of Chromium's TMPDIR socket paths.
    report = {'commit':output('git','rev-parse','HEAD'), 'platform':platform.platform(), 'checks':[]}
    report_file = report_dir / 'qualification.json'

    def record():
        report['passed'] = sum(row['result']=='pass' for row in report['checks'])
        report['failed'] = sum(row['result']=='fail' for row in report['checks'])
        report_file.write_text(json.dumps(report,indent=2)+'\n')

    def run(label, command, extra=None):
        print('Running ' + label, flush=True)
        start = time.monotonic()
        process_env = {**env,**(extra or {})}
        if command[0] == 'cargo':
            process_env['TMPDIR'] = str(work)
        result = subprocess.run(command, cwd=ROOT, env=process_env)
        report['checks'].append({'check':label,'result':'pass' if result.returncode==0 else 'fail',
                                 'seconds':round(time.monotonic()-start,2)})
        record()
        result.check_returncode()

    def python(script, *args):
        # Centralize the work location for fixtures using tempfile.TemporaryDirectory().
        # Avoid TMPDIR when starting browsers; their session sockets have small path limits.
        fixture = ROOT / 'web/tests' / script
        launcher = "import runpy,sys,tempfile;tempfile.tempdir=sys.argv.pop(1);sys.argv.pop(0);runpy.run_path(sys.argv[0],run_name='__main__')"
        return [sys.executable,'-c',launcher,str(work),str(fixture),*map(str,args)]

    run('Build locked public bundle',['node','web/build.mjs'])
    dist = ROOT/'dist/web'
    manifest = json.loads((dist/'offline.json').read_text())
    report.update({'build':manifest['version'],'wasmSha256':hashlib.sha256((dist/'relate/relate_bg.wasm').read_bytes()).hexdigest(),
                   'wasmVersion':json.loads((ROOT/'web/package-lock.json').read_text())['packages']['node_modules/@relate/relate-wasm']['version'],
                   'legacyBuilds':{},'node':output('node','--version'),'chromium':output(env['CHROME_BIN'],'--version')})
    import importlib.util
    spec=importlib.util.spec_from_file_location('release_fixtures',HERE/'legacy-browser.py')
    released=importlib.util.module_from_spec(spec)
    spec.loader.exec_module(released)
    for version,commit in released.VERSIONS.items():
        report['legacyBuilds'][str(version)]=output('git','rev-parse',commit+'^{commit}')
    # Fail if an extra file was ever copied into the deployment outside the public manifest.
    expected={item['url'].lstrip('/') for item in manifest['assets']} | {'sw.js','offline.json','.studio-web-build'}
    actual={p.relative_to(dist).as_posix() for p in dist.rglob('*') if p.is_file()}
    if actual != expected:
        raise ValueError('Public artifact inventory differs from the candidate manifest.')
    record()
    with server(env) as site:
        env['STUDIO_TEST_URL']=site
        if 'migration' in groups:
            run('Web unit, release and cache contracts',['npm','--prefix','web','test'])
            run('Released IndexedDB manifests, including photo limit',python('storage/legacy-browser.py','--large'))
            for name in ('legacy-inventory','fence-browser','schema-browser','media-browser','upgrade-browser',
                         'migration-resume','paused-resume','restore-publication','fault-browser','rescue-browser'):
                run(name,python('storage/'+name+'.py'))
        if 'journeys' in groups:
            for name in ('browser-runtime','browser-broker','browser-storage','browser-snapshot','browser-contention',
                         'browser-unavailable','browser-offline-storage','browser-smoke'):
                run(name,['node','web/tests/'+name+'.mjs'])
            run('Full sketchbook journey',['node','web/tests/browser-smoke.mjs','--sketchbook'])
            run('Teaching, access and workshop journeys',python('persona-learning.py'))
        if 'exchange' in groups:
            if not env.get('RELATE_LIB') or not Path(env['RELATE_LIB']).is_file():
                raise RuntimeError('Set RELATE_LIB to the packaged native Relate 1.5.0 engine.')
            report['nativeCLI']=output('relate','--version').splitlines()[0]
            if 'v1.5.0' not in report['nativeCLI']:
                raise RuntimeError('The native contract requires the packaged CLI v1.5.0.')
            run('Native Cypher contract',[sys.executable,'crates/library/tests/test_contract.py'])
            run('Native embedded library including media and concurrent storage',['cargo','test','--locked','-p','studio-library','--','--include-ignored'])
            rust=['cargo','test','--locked','-p','studio-library','--test','web_exchange']
            seed=work/'desktop-v1.json'
            browser=work/'browser-v2.json'
            native=work/'native-v2.json'
            run('Export released desktop fixture',rust+['logical_exchange_round_trips_the_desktop_release_fixture','--','--ignored'],{'DLE_WEB_FIXTURE_OUT':str(seed)})
            exchange=['node','web/tests/browser-smoke.mjs','--exchange']
            run('Import v1 in browser and export revised work',exchange,{'DLE_BROWSER_EXCHANGE_IN':str(seed),'DLE_BROWSER_EXCHANGE_OUT':str(browser),'DLE_EXTEND_EXCHANGE':'yes'})
            run('Restore revised work on native and re-export',rust+['exchange_browser_candidate_through_native','--','--ignored'],{'DLE_BROWSER_EXCHANGE_IN':str(browser),'DLE_BROWSER_EXCHANGE_OUT':str(native)})
            run('Restore native re-export in browser',exchange,{'DLE_BROWSER_EXCHANGE_IN':str(native),'DLE_BROWSER_EXCHANGE_OUT':str(work/'final.json'),'DLE_EXTEND_EXCHANGE':'no'})
        if 'browsers' in groups:
            report['firefox']=output(env.get('FIREFOX_BIN','firefox'),'--version').splitlines()[-1]
            for browser in ('chrome','firefox'):
                for private in (False,True):
                    run(browser+(' private' if private else ' regular'),['node','web/tests/browser-matrix.mjs'],
                        {'STUDIO_BROWSER':browser, 'STUDIO_PRIVATE':'1' if private else '0'})
            cmd=['/usr/bin/python3','web/tests/storage/webkit-matrix.py']
            if not (env.get('DISPLAY') or env.get('WAYLAND_DISPLAY')):
                cmd=['xvfb-run','-a',*cmd]
            run('WebKitGTK capability and recovery',cmd)
        if 'benchmark' in groups:
            run('Paired legacy and OPFS interactive budgets',python('storage/scale-browser.py','--output',report_dir/'benchmark.json'))
    record()
    print(f"Passed {report['passed']} checks. {report_file}",flush=True)

if __name__=='__main__':
    cli=argparse.ArgumentParser(description=__doc__)
    cli.add_argument('--group',choices=GROUPS,action='append',help='Run specific groups. Default runs all five.')
    cli.add_argument('--report-dir',type=Path,default=ROOT/'.studio-state/web-qualification')
    args=cli.parse_args()
    args.report_dir.mkdir(parents=True,exist_ok=True)
    with tempfile.TemporaryDirectory(prefix='dle-',dir=os.environ.get('STUDIO_TEST_PROFILE_ROOT')) as temporary:
        qualify(args.group or GROUPS,args.report_dir.resolve(),Path(temporary))
