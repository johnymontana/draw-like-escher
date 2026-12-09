// The deployment is assembled from this explicit list of public source trees.
import { createHash, randomUUID } from 'node:crypto';
import { mkdir, readFile, writeFile, readdir, stat, rename, rm } from 'node:fs/promises';
import path from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const web = path.dirname(fileURLToPath(import.meta.url));
const project = path.dirname(web);
const content = path.join(project, 'content/studio');
export const defaultOutput = path.join(project, 'dist/web');
const parse = async (file) => JSON.parse(await readFile(file, 'utf8'));
const digest = (data) => createHash('sha256').update(data).digest('hex');

function child(dir, entry) {
  const absolute = path.resolve(dir, entry);
  if (!absolute.startsWith(dir + path.sep)) throw Error('Course path escapes its lesson: ' + entry);
  return absolute;
}

export async function courseData() {
  const pack = await parse(path.join(content, 'pack.json'));
  const seen = new Set();
  const lessons = [];
  for (const entry of pack.lessons) {
    const filename = child(content, entry);
    const lesson = await parse(filename);
    if (!lesson.id || seen.has(lesson.id) || !lesson.steps?.length || !lesson.transfer?.id) {
      throw Error('Invalid lesson or duplicate identifier in ' + entry);
    }
    seen.add(lesson.id);
    for (const asset of [...lesson.assets, ...(lesson.demos || [])]) {
      if (!(await stat(child(path.dirname(filename), asset.path))).isFile())
        throw Error('Missing asset ' + asset.path);
    }
    lessons.push({ ...lesson, base: '/content/' + path.posix.dirname(entry) + '/' });
  }
  for (const lesson of lessons)
    for (const id of lesson.prerequisites || []) {
      if (!seen.has(id)) throw Error('Missing prerequisite ' + id);
    }
  const kitTable = await readFile(path.join(project, 'qa/MATERIALS_KIT.md'), 'utf8');
  const kit = kitTable
    .split('\n## ')[0]
    .split('\n')
    .filter(
      (line) => line.startsWith('| ') && !line.startsWith('| Group') && !line.startsWith('| ---')
    )
    .map((line) => {
      const [group, item, reason] = line
        .slice(1, -1)
        .split('|')
        .map((s) => s.trim());
      return { group, item, reason };
    });
  const reviewChecks = {};
  for (const key of ['shared-contour', 'first-action', 'route-legibility', 'field-evidence']) {
    reviewChecks[key] = (
      await readFile(path.join(project, 'crates/coach/rubrics', key + '.md'), 'utf8')
    ).trim();
  }
  const legacy_rehearsals = await parse(
    path.join(project, 'content/schema/legacy-rehearsals.json')
  );
  return { ...pack, lessons, kit, reviewChecks, legacy_rehearsals };
}

async function files(dir) {
  const result = [];
  for (const ent of (await readdir(dir, { withFileTypes: true })).sort((a, b) =>
    a.name.localeCompare(b.name, 'en')
  )) {
    const file = path.join(dir, ent.name);
    if (ent.isDirectory()) result.push(...(await files(file)));
    else if (ent.isFile()) result.push(file);
  }
  return result;
}

export async function build(output = defaultOutput, migrationMode = process.env.STUDIO_MIGRATION_MODE ?? 'enabled') {
  if (!['enabled', 'paused'].includes(migrationMode))
    throw Error('STUDIO_MIGRATION_MODE must be enabled or paused.');
  await mkdir(path.dirname(output), { recursive: true });
  const temp = output + '.building-' + randomUUID();
  await mkdir(temp);
  const assets = [];
  async function emit(route, bytes) {
    const target = child(temp, route.slice(1));
    await mkdir(path.dirname(target), { recursive: true });
    await writeFile(target, bytes);
    assets.push({ url: route, size: Buffer.byteLength(bytes), hash: digest(bytes) });
  }
  try {
    await emit('/data/course.json', JSON.stringify(await courseData()));
    for (const file of await files(content)) {
      if (/\.(?:json|svg|png|jpg|jpeg|html|md)$/i.test(file))
        await emit(
          '/content/' + path.relative(content, file).split(path.sep).join('/'),
          await readFile(file)
        );
    }
    for (const ent of await readdir(web, { withFileTypes: true })) {
      if (
        ent.isFile() &&
        (/\.(?:js|css)$/.test(ent.name) ||
          ['index.html', 'manifest.webmanifest'].includes(ent.name)) &&
        ent.name !== 'sw.js'
      ) {
        let bytes = await readFile(path.join(web, ent.name));
        if (ent.name === 'storage-migrate.js')
          bytes = bytes.toString().replace('__STUDIO_MIGRATION_MODE__', migrationMode);
        await emit('/' + ent.name, bytes);
      }
    }
    for (const name of [
      'learning.js',
      'library.js',
      'workshop.js',
      'app.js',
      'studio.css',
      'learning.css',
      'library.css',
      'workshop.css',
    ]) {
      if (!assets.some((asset) => asset.url === '/' + name))
        throw Error('Missing required web module ' + name);
    }
    const engine = path.join(web, 'node_modules/@relate/relate-wasm');
    const enginePackage = await parse(path.join(engine, 'package.json'));
    const lock = await parse(path.join(web, 'package-lock.json'));
    if (enginePackage.version !== lock.packages['node_modules/@relate/relate-wasm'].version)
      throw Error('Install the locked Relate runtime with npm ci --prefix web.');
    for (const name of ['relate.js', 'relate_bg.wasm', 'trap.js', 'envelope.js'])
      await emit('/relate/' + name, await readFile(path.join(engine, name)));
    for (const file of await files(path.join(engine, 'snippets'))) {
      if (path.extname(file) === '.js')
        await emit('/relate/' + path.relative(engine, file).split(path.sep).join('/'), await readFile(file));
    }
    await emit('/relate/LICENSE.txt', await readFile(path.join(project, 'packaging/Relate-LICENSE.txt')));
    const queryDir = path.join(project, 'crates/library/queries');
    const queries = {};
    for (const name of (await readdir(queryDir)).sort())
      if (name.endsWith('.cypher'))
        queries[path.basename(name, '.cypher')] = (await readFile(path.join(queryDir, name), 'utf8')).trim();
    await emit('/data/library-queries.json', JSON.stringify(queries));
    const nativeAssets = path.join(project, 'crates/studio/assets');
    for (const file of await files(path.join(nativeAssets, 'fonts'))) {
      if (/\.(ttf|txt)$/.test(file))
        await emit('/fonts/' + path.basename(file), await readFile(file));
    }
    await emit(
      '/icons/drawing-studio.svg',
      await readFile(path.join(nativeAssets, 'icon/drawing-studio.svg'))
    );
    for (const file of await files(path.join(nativeAssets, 'icon/png')))
      await emit('/icons/' + path.basename(file), await readFile(file));
    assets.sort((a, b) => a.url.localeCompare(b.url, 'en'));
    const worker = await readFile(path.join(web, 'sw.js'), 'utf8');
    const version = digest(JSON.stringify(assets) + worker).slice(0, 20);
    await writeFile(path.join(temp, 'offline.json'), JSON.stringify({ version, assets }));
    await writeFile(path.join(temp, 'sw.js'), worker.replace('__STUDIO_VERSION__', version));
    await writeFile(path.join(temp, '.studio-web-build'), 'Drawing Studio static distribution\n');
    // Replace only a previous output created by this builder.
    const old = output + '.previous-' + randomUUID();
    let replace = false;
    try {
      await stat(output);
      replace = true;
    } catch (error) {
      if (error.code !== 'ENOENT') throw error;
    }
    if (replace) {
      await readFile(path.join(output, '.studio-web-build'));
      await rename(output, old);
    }
    try {
      await rename(temp, output);
    } catch (error) {
      if (replace) await rename(old, output);
      throw error;
    }
    if (replace) await rm(old, { recursive: true, force: true });
    return {
      version,
      files: assets.length,
      size: assets.reduce((sum, asset) => sum + asset.size, 0),
    };
  } catch (error) {
    await rm(temp, { recursive: true, force: true });
    throw error;
  }
}

if (process.argv[1] && pathToFileURL(path.resolve(process.argv[1])).href === import.meta.url) {
  console.log(await build());
}
