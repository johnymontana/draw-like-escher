import { demoData, demoPlayer } from './lesson-demos.js';
import { el, oriented, stageLabel, sessionKit, predictionPlate } from './lesson-ui.js';

const printStyles = `
  @page{margin:15mm}
  body{margin:0;color:#171717;font:12pt/1.5 Georgia,serif}h1,h2,h3,p,figure{margin:0 0 .55em}
  h1{font-size:23pt}h2{font-size:17pt}h3{font-size:13pt}img,svg{max-width:100%;max-height:100mm;object-fit:contain}figure{break-inside:avoid}
  .print-exercise+.print-exercise{break-before:page}.print-storyboard{display:grid;grid-template-columns:1fr 1fr;gap:5mm}
  .print-storyboard img{max-height:45mm}.mirrored{transform:scaleX(-1)}table{border-collapse:collapse}td,th{padding:3mm;border-bottom:1px solid #aaa;text-align:left}
`;
async function printPage(title, build) {
  const frame = el('iframe', { title: 'Print ' + title, class: 'learning-print-frame' });
  document.body.append(frame);
  try {
    const doc = frame.contentDocument;
    doc.title = title;
    doc.documentElement.lang = 'en';
    doc.head.append(el('style', {}, printStyles));
    await build(doc.body);
    await Promise.all([...doc.images].map((image) => image.decode().catch(() => {})));
    const win = frame.contentWindow;
    win.addEventListener('afterprint', () => frame.remove(), { once: true });
    win.focus();
    win.print();
  } catch (error) {
    frame.remove();
    throw error;
  }
}
export function printCatalog(ctx) {
  return printPage('Drawing Studio · Lesson catalog', (body) => {
    body.append(el('h1', {}, 'Drawing Studio'), el('p', {}, 'Lesson catalog'));
    for (const topic of ctx.pack.topics) {
      body.append(
        el('h2', {}, topic.title),
        el(
          'ol',
          {},
          ctx.pack.lessons
            .filter((l) => l.topic === topic.id)
            .map((unit) => el('li', {}, unit.title))
        )
      );
    }
  });
}
export function printLesson(ctx, unit, step, packet = false) {
  return printPage(
    unit.title + (packet ? ' · Lesson packet' : ' · Exercise card'),
    async (body) => {
      const left = ctx.settings.leftHanded;
      const stages = packet ? [...unit.steps, unit.transfer] : [step],
        shown = new Map();
      for (const s of stages) {
        const section = el('section', { class: 'print-exercise' }),
          asset = unit.assets.find((a) => a.id === s.asset);
        const index = unit.steps.indexOf(s);
        section.append(
          el('p', {}, 'Drawing Studio · ' + (packet ? 'Lesson packet' : 'Exercise card')),
          el('h1', {}, unit.title),
          el(
            'p',
            {},
            index < 0 ? 'Independent drawing' : 'Step ' + (index + 1) + ' · ' + stageLabel(s)
          ),
          el(
            'h2',
            {},
            oriented(
              unit,
              s.headline || (index < 0 ? 'Draw from a new subject' : stageLabel(s)),
              left
            )
          ),
          el('p', {}, oriented(unit, s.prompt, left))
        );
        if (s.minutes) section.append(el('p', {}, s.minutes + ' min'));
        if (s.repetitions) section.append(el('p', {}, 'Repetitions · ' + s.repetitions));
        if (asset) {
          const question = predictionPlate(unit, s);
          const desc = question?.description || (left && asset.left_hand_description) || asset.description;
          section.append(
            el(
              'figure',
              {},
              el('img', {
                src: new URL(unit.base + (question?.path || asset.path), location.origin),
                alt: desc,
                class: left && asset.left_hand_description ? 'mirrored' : '',
              }),
              el('figcaption', {}, desc),
              el('small', {}, asset.attribution)
            )
          );
        }
        const criterion =
          unit.criteria.find((c) => c.id === s.criterion) || (!packet && unit.criteria[0]);
        if (criterion)
          section.append(
            el(
              'h3',
              {},
              ['drill', 'example'].includes(s.kind) ? 'Practice check' : 'Check your drawing'
            ),
            el(
              'p',
              {},
              (criterion.label || criterion.id.replace(/-/g, ' ')) +
                ' · ' +
                oriented(unit, criterion.prompt, left)
            )
          );
        const meta = unit.demos?.find((d) => d.id === s.demo);
        if (packet && meta) {
          if (!shown.has(meta.id)) shown.set(meta.id, index);
          const first = shown.get(meta.id);
          if (s.demo_still)
            section.append(
              el(
                'p',
                {},
                'For this step, look at still ' +
                  s.demo_still +
                  ' of the storyboard under step ' +
                  (first + 1) +
                  '.'
              )
            );
          else if (first !== index)
            section.append(el('p', {}, 'Use the storyboard under step ' + (first + 1) + '.'));
        }
        if (meta && (!packet || shown.get(meta.id) === index)) {
          const { data, base } = await demoData(unit, meta, ctx.signal);
          const gallery = el('div', { class: 'print-storyboard' }),
            stills = data.photographs || data.stills;
          for (const [i, still] of stills.entries()) {
            let src;
            if (data.photographs) src = new URL(left ? still.left : still.right, base).href;
            else {
              const player = demoPlayer(
                { ...ctx, settings: { ...ctx.settings, reducedMotion: true } },
                unit,
                meta,
                { data, base },
                { startStill: i }
              );
              // Wait for photographic dissolves before reading their canvas.
              if (data.dissolve) {
                const sharp = new Image(),
                  grouped = new Image();
                sharp.src = new URL(data.dissolve.sharp, base);
                grouped.src = new URL(data.dissolve.grouped, base);
                await Promise.all([sharp.decode(), grouped.decode()]);
                await new Promise((resolve) => requestAnimationFrame(resolve));
              }
              src = player.querySelector('canvas').toDataURL('image/png');
            }
            const text = oriented(unit, still.text, left);
            gallery.append(
              el('figure', {}, el('img', { src, alt: text }), el('figcaption', {}, text))
            );
          }
          section.append(el('h3', {}, data.title), gallery, el('small', {}, meta.attribution));
        }
        if (packet && s === unit.transfer) {
          const checks = unit.criteria.filter((c) =>
            s.supporting_criteria
              ? s.supporting_criteria.includes(c.id)
              : c.skill !== criterion.skill
          );
          if (checks.length)
            section.append(
              el(
                'ul',
                {},
                checks.map((c) =>
                  el(
                    'li',
                    {},
                    (c.label || c.id.replace(/-/g, ' ')) + ' · ' + oriented(unit, c.prompt, left)
                  )
                )
              )
            );
          section.append(
            el('p', {}, 'Page and date ___________________________'),
            el('p', {}, 'Which mark would you change on your next attempt?')
          );
        }
        if (!packet) {
          if (s !== unit.transfer)
            section.append(
              el('h3', {}, 'Try a fresh subject'),
              el('p', {}, oriented(unit, unit.transfer.prompt, left))
            );
          section.append(
            el('p', {}, 'Notebook and page _______________________'),
            el(
              'p',
              {},
              'What changed in your drawing? ____________________________________________'
            )
          );
        }
        if ((!packet || index === 0) && ctx.pack.kit?.length)
          section.append(
            el('h3', {}, 'Drawing kit'),
            el('p', {}, sessionKit(unit, s).join(' · '))
          );
        body.append(section);
      }
    }
  );
}
const ns = 'http://www.w3.org/2000/svg';
function svgEl(name, props = {}) {
  const node = document.createElementNS(ns, name);
  for (const [k, v] of Object.entries(props)) node.setAttribute(k, v);
  return node;
}
export function printWarmup() {
  const seed = crypto.getRandomValues(new Uint32Array(1))[0];
  return printPage('Five-minute pencil warm-up', (body) => {
    let state = BigInt(seed) ^ 0x5eedd81150000000n;
    const mask = (1n << 64n) - 1n;
    function next() {
      state = (state + 0x9e3779b97f4a7c15n) & mask;
      let z = state;
      z = ((z ^ (z >> 30n)) * 0xbf58476d1ce4e5b9n) & mask;
      z = ((z ^ (z >> 27n)) * 0x94d049bb133111ebn) & mask;
      return z ^ (z >> 31n);
    }
    function range(lo, hi) {
      return lo + (Number(next() >> 11n) / 2 ** 53) * (hi - lo);
    }
    function integer(lo, hi) {
      return lo + Number(next() % BigInt(hi - lo + 1));
    }
    const plate = (height, label) =>
      svgEl('svg', {
        width: '180mm',
        height: height + 'mm',
        viewBox: '0 0 180 ' + height,
        role: 'img',
        'aria-label': label,
      });
    const box = (svg, x, y, width, height) =>
      svg.append(
        svgEl('rect', { x, y, width, height, fill: 'none', stroke: '#555', 'stroke-width': 0.3 })
      );
    function section(title, words, paper) {
      body.append(el('h2', {}, title), el('p', {}, words), paper);
    }
    body.append(
      el('h1', {}, 'Five-minute pencil warm-up'),
      el('p', {}, 'Print at actual size · Sheet ' + seed)
    );
    const lines = plate(52, 'Eight pairs of dots');
    for (let i = 0; i < 8; i++) {
      const x = ((i % 4) + 0.5) * 45,
        y = (Math.floor(i / 4) + 0.5) * 26,
        angle = range(0, Math.PI),
        dx = Math.cos(angle),
        dy = -Math.sin(angle);
      const half =
        range(0.75, 1) *
        Math.min(19.5 / Math.max(Math.abs(dx), 1e-9), 10 / Math.max(Math.abs(dy), 1e-9));
      const dir = next() % 2n === 0n ? 1 : -1;
      for (const sign of [-dir, dir])
        lines.append(
          svgEl('circle', { cx: x + sign * dx * half, cy: y + sign * dy * half, r: 0.65 })
        );
    }
    section(
      'Ghosted lines',
      'Rehearse twice above each pair of dots. Join them with one light stroke.',
      lines
    );
    const ellipses = plate(34, 'Five bounding boxes for ellipses');
    for (let i = 0; i < 5; i++) {
      const w = range(20, 31),
        h = range(7, 28);
      box(ellipses, i * 36 + (36 - w) / 2, (34 - h) / 2, w, h);
    }
    section('Ellipses', 'Draw one continuous ellipse touching each of the four sides.', ellipses);
    const hatches = plate(40, 'Four boxes at different hatch angles'),
      angles = [0, 30, 45, 60, 90, 120, 135, 150];
    for (let i = angles.length - 1; i > 0; i--) {
      const j = integer(0, i);
      [angles[i], angles[j]] = [angles[j], angles[i]];
    }
    angles.slice(0, 4).forEach((a, i) => {
      box(hatches, i * 45 + 4.5, 8, 36, 26);
      const t = svgEl('text', { x: i * 45 + 4.5, y: 6, 'font-size': 4 });
      t.textContent = a + '°';
      hatches.append(t);
    });
    section('Hatching', 'Fill each box with evenly spaced parallel strokes at its angle.', hatches);
    const ladders = plate(40, 'Two pressure ladders');
    for (let row = 0; row < 2; row++) {
      const n = integer(5, 8),
        light = next() % 2n === 0n,
        x = (180 - n * 17) / 2;
      const label = svgEl('text', { x, y: row * 20 + 4, 'font-size': 3 });
      label.textContent = light ? 'Light to dark' : 'Dark to light';
      ladders.append(label);
      for (let col = 0; col < n; col++) box(ladders, x + col * 17, row * 20 + 6, 17, 11);
    }
    section('Pressure ladders', 'Use one pencil to make each cell a different value.', ladders);
  });
}
