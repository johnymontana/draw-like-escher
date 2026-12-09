import assert from 'node:assert/strict';
import test from 'node:test';
import { localRoute,routeParts,routeQuery } from '../private-routes.js';

test('private routes survive cold reload without drawing identifiers in the request target',()=>{
  const origin='https://studio.example';
  for(const raw of ['/sketchbook/page/alpha','/sketchbook/choose/bravo','/sketchbook/compare/alpha/bravo']){
    const safe=new URL(localRoute(raw,origin),origin);
    assert.doesNotMatch(safe.pathname+safe.search,/alpha|bravo/);
    assert.deepEqual(routeParts(safe),raw.split('/').filter(Boolean));
    assert.equal(localRoute(safe,origin),safe.pathname+safe.search+safe.hash);
  }
  for(const raw of ['/bench/review?page=alpha&earlier=bravo','/bench/print/cards?flow=alpha']){
    const safe=new URL(localRoute(raw,origin),origin);
    assert.doesNotMatch(safe.pathname+safe.search,/alpha|bravo/);
    assert.deepEqual([...routeQuery(safe)],[...new URL(raw,origin).searchParams]);
  }
  assert.equal(localRoute('/lesson/mug/first-draft?example=1',origin),'/lesson/mug/first-draft?example=1');
});
