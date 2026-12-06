import { tile, terrain, guides } from './workshop-tools.js';
import { publication, screens } from './workshop-publishing.js';
import { review } from './workshop-review.js';
import { el, mount } from './workshop-dom.js';

const tools = [
  ['tile', 'Tile preview', 'Follow a shared edge through nine copies.', 'escher-tile', 'nine'],
  [
    'terrain',
    'Terrain profile',
    'Survey a path across a hillside and plot the rise.',
    'maps-contours',
    'hill',
  ],
  [
    'paper',
    'Paper screens',
    'Watch a reader use three drawings as a prototype.',
    'ui-flow',
    'states',
  ],
];
const show = { tile, terrain, paper: screens, measure: guides, review };
export async function renderWorkshop(ctx) {
  const [, tool, format] = ctx.route;
  if (tool === 'print') return publication(ctx, format);
  if (show[tool]) return show[tool](ctx);
  if (tool) {
    mount(ctx, 'Tool unavailable', 'Choose a tool from the Bench.');
    return;
  }
  const host = mount(
    ctx,
    'Workshop bench',
    'Test a construction with the marks you make on paper.'
  );
  const cards = el('div', { class: 'ws-tools' });
  const link = (path, title, children = []) =>
    el(
      'a',
      {
        href: path,
        onclick: (e) => {
          if (e.button === 0 && !e.ctrlKey && !e.metaKey && !e.shiftKey && !e.altKey) {
            e.preventDefault();
            ctx.go(path);
          }
        },
      },
      ...children,
      title
    );
  for (const [id, title, desc, lessonId, assetId] of tools) {
    const l = ctx.pack.lessons.find((v) => v.id === lessonId),
      a = l?.assets.find((v) => v.id === assetId);
    const art = a
      ? el('img', { src: l.base + a.path, alt: a.description || '', loading: 'lazy' })
      : null;
    cards.append(
      el(
        'article',
        { class: 'ws-tool-card' },
        art,
        el('h2', {}, link('/bench/' + id, title)),
        el('p', {}, desc)
      )
    );
  }
  host.append(
    cards,
    el(
      'section',
      { class: 'ws-publishing' },
      el('h2', {}, 'Take work to paper'),
      link('/bench/print/edition', 'Print edition'),
      link('/bench/print/guide', 'Foldable field guide'),
      link('/bench/print/cards?blank=1', 'Blank screen cards')
    )
  );
}
