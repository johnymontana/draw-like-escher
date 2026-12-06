export function el(tag, attrs = {}, ...children) {
  const node = document.createElement(tag);
  for (const [key, value] of Object.entries(attrs)) {
    if (value === undefined || value === null || value === false) continue;
    if (key.startsWith('on')) node.addEventListener(key.slice(2), value);
    else if (key === 'class') node.className = value;
    else if (key === 'text') node.textContent = value;
    else node.setAttribute(key, value === true ? '' : value);
  }
  node.append(...children.flat().filter((c) => c !== null && c !== undefined));
  return node;
}
export const button = (text, fn, attrs = {}) =>
  el('button', { type: 'button', class: 'button', onclick: fn, ...attrs }, text);
export const action = (text, fn, attrs = {}) =>
  button(text, fn, { class: 'button primary', ...attrs });
export const row = (...children) => el('div', { class: 'ws-actions' }, ...children);
export const group = (title, ...children) =>
  el('section', { class: 'ws-panel' }, el('h2', {}, title), ...children);
export const label = (name, control) =>
  el('label', { class: 'ws-field' }, el('span', {}, name), control);
export function mount(ctx, title, description) {
  const node = el(
    'article',
    { class: 'workshop' },
    el(
      'header',
      { class: 'ws-header' },
      el('h1', {}, title),
      description ? el('p', {}, description) : null
    )
  );
  ctx.root.replaceChildren(node);
  return node;
}
export function graphic(name, attrs = {}) {
  const node = document.createElementNS('http://www.w3.org/2000/svg', name);
  for (const [k, v] of Object.entries(attrs)) node.setAttribute(k, v);
  return node;
}
export const line = (a, b, attrs = {}) =>
  graphic('line', { x1: a[0], y1: a[1], x2: b[0], y2: b[1], ...attrs });
export const dot = (p, r, attrs = {}) => graphic('circle', { cx: p[0], cy: p[1], r, ...attrs });
export function editSurface(viewBox, name, cursor, place, move, draw) {
  const svg = graphic('svg', {
    viewBox,
    tabindex: '0',
    role: 'group',
    'aria-label': name + '. Use arrows to move, Space or Enter to mark.',
    class: 'ws-surface',
  });
  function keyboard(event) {
    const step = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] }[
      event.key
    ];
    if (step) {
      event.preventDefault();
      event.stopPropagation();
      move(step, event.shiftKey ? 4 : 1);
      draw();
    } else if (event.key === ' ' || event.key === 'Enter') {
      event.preventDefault();
      event.stopPropagation();
      place(cursor());
      draw();
    }
  }
  svg.addEventListener('keydown', keyboard);
  svg.addEventListener('pointerdown', (event) => {
    const matrix = svg.getScreenCTM();
    if (!matrix) return;
    const p = new DOMPoint(event.clientX, event.clientY).matrixTransform(matrix.inverse());
    svg.focus();
    place([p.x, p.y]);
    draw();
  });
  return svg;
}
export function download(file, name) {
  const url = URL.createObjectURL(file),
    a = el('a', { download: name, href: url });
  a.click();
  setTimeout(() => URL.revokeObjectURL(url), 10000);
}
export function asDataUrl(blob) {
  return new Promise((resolve, reject) => {
    const reader = new FileReader();
    reader.onload = () => resolve(reader.result);
    reader.onerror = () => reject(reader.error);
    reader.readAsDataURL(blob);
  });
}
export function resourceUrl(blob, signal) {
  const url = URL.createObjectURL(blob);
  if (signal.aborted) {
    URL.revokeObjectURL(url);
    return '';
  }
  signal.addEventListener('abort', () => URL.revokeObjectURL(url), { once: true });
  return url;
}
export const titleOf = (page, pack) =>
  [
    page.caption || pack.lessons.find((l) => l.id === page.lesson_id)?.title || page.lesson_id,
    page.paper_page ? 'Notebook ' + page.paper_page : '',
    new Date(page.captured_at_ms).toLocaleDateString(),
  ]
    .filter(Boolean)
    .join(' · ');

// A changed study can keep its reference when the installed exercise and criterion still describe it.
export function studyContext(pack, query, page) {
  const lesson = pack.lessons.find((unit) => unit.id === (page?.lesson_id || query.get('lesson')));
  const exerciseId = page?.exercise_id || query.get('step');
  const step = lesson && [...lesson.steps, lesson.transfer].find((item) => item.id === exerciseId);
  const current =
    page &&
    step &&
    lesson.criteria.some(
      (item) =>
        item.id === page.criterion_id &&
        item.skill === page.skill_id &&
        item.prompt === page.criterion_prompt
    );
  return { lesson, step: step || (!exerciseId && lesson?.steps[0]), current: Boolean(current) };
}
