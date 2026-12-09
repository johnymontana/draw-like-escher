import { teachingValue } from './storage-availability.js';
import { getSetting } from './library-store.js';
import {
  button,
  disclosure,
  el,
  lessonPath,
  link,
  linkedWords,
  oriented,
  plate,
} from './lesson-ui.js';
import { demoData, demoPlayer } from './lesson-demos.js';
import { printWarmup } from './lesson-print.js';

function collection(pack) {
  const glossary = [],
    masters = [],
    demos = [],
    problems = [];
  for (const unit of pack.lessons) {
    for (const asset of unit.assets) {
      for (const term of asset.glossary || []) glossary.push({ unit, asset, term });
      if (asset.master_study) masters.push({ unit, asset, study: asset.master_study });
    }
    for (const item of unit.demos || []) demos.push({ unit, item });
    for (const step of unit.steps)
      if (step.troubleshooting) problems.push({ unit, step, problem: step.troubleshooting });
  }
  glossary.sort((a, b) => a.term.term.localeCompare(b.term.term));
  return { glossary, masters, demos, problems };
}
function back(ctx, label = 'Return to drawing') {
  return button(label, () => ctx.back());
}
function nav(ctx, active) {
  const links = [
    ['demos', 'Demonstrations', '/techniques'],
    ['glossary', 'Illustrated glossary', '/techniques/glossary'],
    ['masters', 'Master studies', '/techniques/masters'],
  ];
  return el(
    'nav',
    { 'aria-label': 'Technique library', class: 'learning-tabs' },
    links.map(([id, label, path]) => {
      const a = link(ctx, label, path, '', { replace: true });
      if (id === active) a.setAttribute('aria-current', 'page');
      return a;
    })
  );
}
function exercise(ctx, entry, canOpen = false) {
  const { unit, step, problem } = entry,
    asset = unit.assets.find((a) => a.id === step.asset);
  return el(
    'article',
    { class: 'learning-reference-study' },
    el('p', { class: 'eyebrow' }, 'On paper'),
    el('h2', {}, problem.symptom),
    el('p', {}, problem.cause),
    el('h3', {}, problem.drill),
    el('p', {}, linkedWords(ctx, unit, step.prompt)),
    asset && plate(unit, asset, ctx.settings),
    canOpen && link(ctx, 'Start this exercise', lessonPath(unit, step), 'button primary')
  );
}
export async function referencePage(ctx, resume) {
  const { route, pack } = ctx,
    index = collection(pack);
  const shell = el('article', { class: 'learning-reference' });
  ctx.root.replaceChildren(shell);
  if (route[0] === 'help') {
    const current = pack.lessons.find((l) => l.id === resume?.lesson_id);
    const ranked = index.problems.toSorted(
      (a, b) =>
        (a.unit.id === current?.id ? 0 : a.unit.topic === current?.topic ? 1 : 2) -
        (b.unit.id === current?.id ? 0 : b.unit.topic === current?.topic ? 1 : 2)
    );
    let entry =
      index.problems.find((p) => p.unit.id === route[1] && p.step.id === route[2]) || ranked[0];
    const select = el(
      'select',
      { 'aria-label': 'Choose a drawing problem' },
      ranked.map((p) =>
        el(
          'option',
          { value: p.unit.id + '/' + p.step.id, selected: p === entry },
          p.problem.symptom
        )
      )
    );
    const catalog = ctx.query.get('from') === 'catalog';
    const paper = el('div', {}, entry && exercise(ctx, entry, catalog));
    select.addEventListener('change', () => {
      entry = ranked.find((p) => p.unit.id + '/' + p.step.id === select.value);
      paper.replaceChildren(exercise(ctx, entry, catalog));
    });
    shell.append(
      el('p', { class: 'eyebrow' }, 'At the easel'),
      el('h1', {}, catalog ? 'Drawing troubleshooting' : 'Drawing help'),
      el(
        'div',
        { class: 'learning-actions' },
        back(ctx, catalog ? 'Return to lessons' : 'Return to drawing'),
        link(ctx, 'Technique library', '/techniques', 'button')
      ),
      el('label', { class: 'learning-picker' }, 'Choose a drawing problem', select),
      paper
    );
    return;
  }
  if (route[0] === 'warmup') {
    const entry = index.demos.find((d) => d.unit.id === 'marks' && d.item.id === 'follow-along');
    shell.append(
      el('p', { class: 'eyebrow' }, 'Pencil practice'),
      el('h1', {}, 'One-minute warm-up'),
      el('p', {}, 'Three lines, then three ellipses. Rehearse twice in the air and draw on three.'),
      el(
        'div',
        { class: 'learning-actions' },
        back(ctx),
        button('Print five-minute warm-up sheet', () => printWarmup())
      )
    );
    if (entry) await loadDemo(ctx, shell, entry);
    return;
  }
  const tab = route[1] || 'demos';
  shell.append(
    el('p', { class: 'eyebrow' }, 'At the easel'),
    el('h1', {}, 'Technique library'),
    nav(ctx, tab),
    el('div', { class: 'learning-actions' }, back(ctx))
  );
  if (tab === 'glossary') {
    const entry =
      index.glossary.find((g) => g.term.term.toLowerCase() === (route[2] || '').toLowerCase()) ||
      index.glossary[0];
    const search = el('input', {
      type: 'search',
      'aria-label': 'Find a drawing term',
      placeholder: 'Find a term',
    });
    const glossaryList = el('div', { class: 'term-list' });
    const filter = () => {
      const found = index.glossary.filter((g) =>
        [g.term.term, ...(g.term.aliases || [])]
          .join(' ')
          .toLowerCase()
          .includes(search.value.toLowerCase())
      );
      glossaryList.replaceChildren(
        ...(found.length
          ? found.map((g) =>
              link(
                ctx,
                g.term.term,
                '/techniques/glossary/' + encodeURIComponent(g.term.term),
                '',
                { replace: true }
              )
            )
          : [el('p', {}, 'No matching terms.')])
      );
    };
    search.addEventListener('input', filter);
    filter();
    shell.append(
      el('h2', {}, 'Illustrated glossary'),
      el(
        'div',
        { class: 'learning-directory' },
        el('div', { class: 'learning-picker' }, search, glossaryList),
        entry &&
          el(
            'section',
            {},
            el('h2', {}, entry.term.term),
            el('p', {}, entry.term.definition),
            el('p', {}, entry.term.observation),
            plate(entry.unit, entry.asset, ctx.settings)
          )
      )
    );
    return;
  }
  if (tab === 'masters') {
    const entry = index.masters.find((g) => g.asset.id === route[2]) || index.masters[0];
    shell.append(
      el('h2', {}, 'Master studies'),
      el(
        'div',
        { class: 'learning-directory' },
        el(
          'nav',
          { 'aria-label': 'Master studies', class: 'term-list' },
          index.masters.map((g) =>
            link(ctx, g.study.title, '/techniques/masters/' + encodeURIComponent(g.asset.id), '', {
              replace: true,
            })
          )
        ),
        entry &&
          el(
            'section',
            {},
            el('h2', {}, entry.study.title),
            el('p', {}, entry.study.prompt),
            plate(entry.unit, entry.asset, ctx.settings)
          )
      )
    );
    return;
  }
  const unit = pack.lessons.find((l) => l.id === resume?.lesson_id),
    step = unit?.steps.find((s) => s.id === resume?.exercise_id);
  const entry =
    index.demos.find((d) => d.unit.id === route[2] && d.item.id === route[3]) ||
    index.demos.find((d) => d.unit === unit && d.item.id === step?.demo) ||
    index.demos.find((d) => d.unit === unit) ||
    index.demos[0];
  const select = el(
    'select',
    { 'aria-label': 'Choose a demonstration' },
    index.demos.map((d) =>
      el(
        'option',
        { value: d.unit.id + '/' + d.item.id, selected: d === entry },
        d.unit.title + ' · ' + d.item.id.replaceAll('-', ' ')
      )
    )
  );
  select.addEventListener('change', () =>
    ctx.go('/techniques/demos/' + select.value, { replace: true })
  );
  shell.append(el('label', { class: 'learning-picker' }, 'Choose a demonstration', select));
  if (entry) await loadDemo(ctx, shell, entry);
}
export async function loadDemo(ctx, parent, { unit, item }, startStill = 0) {
  const placeholder = el(
    'div',
    { class: 'learning-demo-slot', 'aria-busy': 'true' },
    el('p', {}, 'Loading demonstration…')
  );
  parent.append(placeholder);
  try {
    const [loaded, playbackRate] = await Promise.all([
      demoData(unit, item, ctx.signal),
      teachingValue(() => getSetting('demo.speed', 1), 1),
    ]);
    if (ctx.signal.aborted) return;
    placeholder.replaceChildren(demoPlayer(ctx, unit, item, loaded, { startStill, playbackRate }));
  } catch (error) {
    if (!ctx.signal.aborted)
      placeholder.replaceChildren(
        el('p', { role: 'status' }, error.message),
        button('Try again', () => {
          placeholder.remove();
          loadDemo(ctx, parent, { unit, item }, startStill);
        })
      );
  } finally {
    placeholder.removeAttribute('aria-busy');
  }
}
