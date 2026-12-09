import http from 'node:http';
import { createReadStream } from 'node:fs';
import { readFile, stat } from 'node:fs/promises';
import path from 'node:path';
import { defaultOutput } from './build.mjs';

const config = JSON.parse(await readFile(new URL('../vercel.json', import.meta.url), 'utf8'));
const headerRules = config.headers.map(({ source, headers }) => ({
  route: new RegExp('^' + source + '$'),
  headers: Object.fromEntries(headers.map(({ key, value }) => [key, value])),
}));
const types = {
  '.wasm': 'application/wasm',
  '.js': 'text/javascript',
  '.json': 'application/json',
  '.css': 'text/css',
  '.html': 'text/html; charset=utf-8',
  '.webmanifest': 'application/manifest+json',
  '.png': 'image/png',
  '.jpg': 'image/jpeg',
  '.jpeg': 'image/jpeg',
  '.svg': 'image/svg+xml',
  '.ttf': 'font/ttf',
  '.md': 'text/plain',
  '.txt': 'text/plain',
};
const port = Number(process.env.PORT || 4173);
await stat(path.join(defaultOutput, 'index.html'));
http
  .createServer(async (req, res) => {
    try {
      if (!['HEAD', 'GET'].includes(req.method)) {
        res.writeHead(405).end();
        return;
      }
      const url = new URL(req.url, 'http://localhost');
      const route = decodeURIComponent(url.pathname);
      if (route.split('/').some((part) => part.startsWith('.'))) {
        res.writeHead(404).end();
        return;
      }
      const filename = path.resolve(defaultOutput, '.' + route);
      if (filename !== defaultOutput && !filename.startsWith(defaultOutput + path.sep)) {
        res.writeHead(404).end();
        return;
      }
      const isPage =
        /^\/(?:$|(?:desk|lesson|catalog|pinup|techniques|help|warmup|sketchbook|bench)(?:\/|$))/.test(
          route
        );
      const file = isPage ? path.join(defaultOutput, 'index.html') : filename;
      if (!(await stat(file)).isFile()) throw Error('Missing file');
      res.writeHead(200, {
        'Content-Type': types[path.extname(file)] || 'application/octet-stream',
        'X-Content-Type-Options': 'nosniff',
        'Cache-Control': 'no-cache',
        ...Object.assign({}, ...headerRules.filter((rule) => rule.route.test(route)).map((rule) => rule.headers)),
      });
      if (req.method === 'HEAD') res.end();
      else
        createReadStream(file)
          .on('error', () => res.destroy())
          .pipe(res);
    } catch {
      res.writeHead(404, { 'Content-Type': 'text/plain' }).end('Page or file not found');
    }
  })
  .listen(port, '127.0.0.1', () => console.log('Drawing Studio: http://127.0.0.1:' + port));
