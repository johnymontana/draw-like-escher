"""Use the released WASM engine with the native four-case contract and browser schema."""
import importlib.util
from pathlib import Path
import shutil
import tempfile
import unittest
import json
from uuid import uuid4

HERE = Path(__file__).resolve().parent
def module(name,path):
    spec=importlib.util.spec_from_file_location(name,path)
    result=importlib.util.module_from_spec(spec);spec.loader.exec_module(result);return result
driver=module('legacy',HERE/'legacy-browser.py')
repo=driver.ROOT
contract=module('contract',repo/'crates/library/tests/test_contract.py')
with tempfile.TemporaryDirectory(prefix='studio-schema-') as temp:
    root=Path(temp)
    shutil.copytree(repo/'web/node_modules/@relate/relate-wasm',root/'relate')
    shutil.copy(repo/'web/storage-graph.js',root)
    (root/'index.html').write_text('<!doctype html><title>Schema qualification</title>')
    queries={p.stem:p.read_text() for p in (repo/'crates/library/queries').glob('*.cypher')}
    (root/'queries.json').write_text(json.dumps(queries))
    (root/'worker.js').write_text("""
import init,{RelateDb} from './relate/relate.js';
import * as graph from './storage-graph.js';
const ready=init();
onmessage=async({data})=>{
 let db;
 try {
   await ready;
   db=await RelateDb.open('opfs://'+data.database);
   const results=[];
   if(data.graph){
     const native=await (await fetch('./queries.json')).json();
     graph.installSchema(db,native);
     graph.transaction(db,()=>{graph.createGeneration(db,'initial');graph.publish(db,'initial',0)});
     const page={id:'abc',lesson_id:'mug',version:1,exercise_id:'rim',criterion_id:'edge',criterion_prompt:'How clear?',skill_id:'edge',captured_at_ms:1,caption:'Mug',mode:'guided',judgment:{source:'self-review',outcome:'observed',observation:'A visible edge.'}};
     const command={generation:'initial',revision:0,operation:'save-a',signature:'a',changes:[{table:'pages',key:page.id,value:page}]};
     function check(test){if(!test)throw Error('graph contract failed');}
     check(graph.commitChanges(db,native,command).revision===1);
     check(graph.commitChanges(db,native,command).revision===1);
     try{graph.commitChanges(db,native,{...command,signature:'changed'});throw Error('unexpected')}catch(e){check(e.message.includes('Conflicting'))}
     check(graph.commitChanges(db,native,{...command,operation:'b'}).conflict);
     try {graph.commitChanges(db,native,{...command,revision:1,operation:'b',changes:[{table:'settings',key:'discard',value:1},{table:'pages',key:'abc',value:{...page,criterion_prompt:'changed'}}]});throw Error('unexpected')}catch(e){check(e.message.includes('no longer matches'))}
     check(!graph.records(db,'initial','settings').length && graph.records(db,'initial','pages')[0][1].caption==='Mug');
     graph.query(db,"MATCH(c:StudioCatalog) SET c.version=9");
     try{graph.catalog(db);throw Error('unexpected')}catch(e){check(e.message.includes('newer studio'))}
   }else for(const s of data.statements){
     if(s==='.begin')db.begin();else if(s==='.commit')db.commit();else if(s==='.rollback')db.rollback();
     else for(const e of db.executeScript(s,JSON.stringify(data.params)).map(JSON.parse)){if(e.error)throw Error(e.error);results.push(e.rows)}
   }
   postMessage({results});
 }catch(e){postMessage({error:String(e)})}finally{db?.free()}
};
""")
    with driver.serve(root) as origin,driver.browser(root/'profile') as (cmd,execute):
        cmd('/url',{'url':origin})
        execute("window.worker=new Worker('./worker.js',{type:'module'});")
        names={}
        def message(payload):
            res=execute('return new Promise((ok,no)=>{worker.onmessage=e=>ok(e.data);worker.onerror=e=>no(Error(e.message));worker.postMessage(arguments[0])});',payload)
            if 'error' in res:raise RuntimeError(res['error'])
            return res['results']
        def run(database,statements,params=None):
            return message(dict(database=names.setdefault(database,uuid4().hex),statements=statements,params=params or {}))
        contract.run=run
        if not unittest.TextTestRunner(verbosity=2).run(unittest.defaultTestLoader.loadTestsFromTestCase(contract.Contract)).wasSuccessful():raise SystemExit(1)
        message(dict(database='schema',graph=True))
        print('Persistent worker confirmed guarded schema, rollback, idempotency, stale revisions and unknown-schema protection.')
