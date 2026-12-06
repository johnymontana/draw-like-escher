import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile, readdir } from 'node:fs/promises';
import { createHash } from 'node:crypto';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { courseData, defaultOutput } from '../build.mjs';

const root = fileURLToPath(new URL('../../', import.meta.url));
test('release catalog preserves every native lesson, skill, criterion, transfer and asset description', async () => {
  const data = await courseData();
  const source = JSON.parse(await readFile(path.join(root, 'content/studio/pack.json')));
  assert.deepEqual(data.topics, source.topics);
  assert.deepEqual(data.skills, source.skills);
  assert.equal(data.lessons.length, source.lessons.length);
  for (const [index, entry] of source.lessons.entries()) {
    const original = JSON.parse(await readFile(path.join(root, 'content/studio', entry)));
    const { base, ...lesson } = data.lessons[index];
    assert.deepEqual(lesson, original);
    assert.equal(base, '/content/' + path.posix.dirname(entry) + '/');
  }
  assert.ok(data.kit.some((row) => row.item === '2H'));
  assert.ok(!data.kit.some((row) => row.group === 'Lesson'));
});
test('published offline inventory covers real static files with the correct hashes', async () => {
  const { assets, version } = JSON.parse(await readFile(path.join(defaultOutput, 'offline.json')));
  assert.equal(new Set(assets.map((a) => a.url)).size, assets.length);
  for (const asset of assets) {
    const bytes = await readFile(path.join(defaultOutput, asset.url.slice(1)));
    assert.equal(bytes.length, asset.size, asset.url);
    assert.equal(createHash('sha256').update(bytes).digest('hex'), asset.hash, asset.url);
  }
  assert.ok((await readFile(path.join(defaultOutput, 'sw.js'), 'utf8')).includes(version));
  assert.ok(assets.every((a) => !/(?:\.studio\.json|\.gguf|\.rl|\/\.git|\.env)$/.test(a.url)));
  const entries = await readdir(defaultOutput);
  assert.ok(!entries.includes('tests') && !entries.includes('build.mjs'));
});
