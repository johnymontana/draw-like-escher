import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import vm from 'node:vm';
import test from 'node:test';
import { createHash, webcrypto } from 'node:crypto';

test('online reads use verified bytes during cache quota failure; offline installation fails',async()=>{
  const worker = await readFile(new URL('../sw.js',import.meta.url),'utf8');
  const bytes = 'synthetic engine asset';
  const cache = { match: async()=>undefined, put: async()=>{throw Error('Injected cache quota');} };
  const asset = {url:'/relate/example',hash:createHash('sha256').update(bytes).digest('hex')};
  const context=vm.createContext({self:{addEventListener(){}},fetch:async()=>new Response(bytes),Response,crypto:webcrypto,cache,asset});
  vm.runInContext(worker,context);
  const run = expr=>vm.runInContext(expr,context);
  assert.equal(await (await run('fetchAsset(cache,asset,false)')).text(),bytes);
  await assert.rejects(run('fetchAsset(cache,asset,true)'),/Injected cache quota/);
  asset.hash='wrong';
  await assert.rejects(run('fetchAsset(cache,asset,false)'),/changed during download/);
});
