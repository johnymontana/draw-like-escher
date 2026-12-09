import { storageProblem, teachingValue } from './storage-availability.js';
import {
  button,
  disclosure,
  el,
  kit,
  lessonPath,
  link,
  linkedWords,
  localDay,
  oriented,
  plate,
  predictionPlate,
  stageLabel,
} from './lesson-ui.js';
import { loadDemo } from './lesson-reference.js';
import { printLesson, printWarmup } from './lesson-print.js';
import { openCapture } from './library.js';
import { finishLearning, setSetting, updateSetting } from './library-store.js';

const clockState = new Map();
const drillCounts = new Map();
function secondsLabel(ms) {
  const s = Math.max(0, Math.ceil(ms / 1000));
  return Math.floor(s / 60) + ':' + String(s % 60).padStart(2, '0');
}
function clock(ctx, unit, stage) {
  const key = unit.id + '/' + stage.id;
  let state = clockState.get(key);
  if (!state) {
    state = { end: Date.now() + stage.minutes * 60000, paused: null, hidden: false };
    clockState.set(key, state);
  }
  const root = el('div', { class: 'learning-clock' }),
    time = el('span', { 'aria-label': 'Time remaining' }),
    controls = el('div', { class: 'learning-actions' }),
    summary = disclosure('Clock options', controls);
  function draw() {
    const remaining = state.paused ?? Math.max(0, state.end - Date.now());
    time.textContent = remaining
      ? secondsLabel(remaining) + ' remaining'
      : 'Practice time finished';
  }
  function render() {
    root.replaceChildren();
    if (state.hidden) {
      root.append(
        button('Show clock', () => {
          state.hidden = false;
          render();
        })
      );
      return;
    }
    draw();
    controls.replaceChildren(
      button(state.paused === null ? 'Pause clock' : 'Resume clock', () => {
        if (state.paused === null) state.paused = Math.max(0, state.end - Date.now());
        else {
          state.end = Date.now() + state.paused;
          state.paused = null;
        }
        render();
      }),
      button('Add one minute', () => {
        if (state.paused === null) state.end = Math.max(state.end, Date.now()) + 60000;
        else state.paused += 60000;
        draw();
      }),
      button('Hide clock', () => {
        state.hidden = true;
        render();
      })
    );
    root.append(time, summary);
  }
  ctx.command('toggle-clock', () => {
    state.hidden = !state.hidden;
    render();
  });
  ctx.command('pause-clock', () => {
    if (state.paused === null) state.paused = Math.max(0, state.end - Date.now());
    else {
      state.end = Date.now() + state.paused;
      state.paused = null;
    }
    render();
  });
  ctx.command('extend-clock', () => {
    if (state.paused === null) state.end = Math.max(state.end, Date.now()) + 60000;
    else state.paused += 60000;
    draw();
  });
  render();
  const timer = setInterval(draw, 1000);
  ctx.signal.addEventListener('abort', () => clearInterval(timer), { once: true });
  return root;
}
function tally(unit, step, resume) {
  let count = Number(resume?.repetitions_done || 0);
  const root = el('div', { class: 'learning-tally' }),
    label = el('output', { 'aria-live': 'polite' }),
    undo = button('Undo', () => save(count - 1)),
    add = button('Count one', () => save(count + 1));
  function render() {
    label.textContent = count + ' of ' + step.repetitions + ' repetitions';
    undo.disabled = count === 0;
    add.disabled = count >= step.repetitions;
  }
  async function save(value) {
    count = Math.max(0, Math.min(step.repetitions, value));
    drillCounts.set(unit.id + '/' + step.id, count);
    render();
    await updateSetting('resume', null, (r) =>
      r?.lesson_id === unit.id && r?.exercise_id === step.id ? { ...r, repetitions_done: count } : r
    );
  }
  root.append(
    label,
    el(
      'div',
      { class: 'learning-actions' },
      add,
      undo,
      button('Reset', () => save(0))
    )
  );
  render();
  return root;
}
export function pinupPath(unit, stage) {
  return '/pinup/' + encodeURIComponent(unit.id) + '/' + encodeURIComponent(stage.id);
}
export async function finishSession(ctx, unit, step) {
  const point = {
    lesson_id: unit.id,
    version: unit.version,
    exercise_id: step.id,
    pinup_for: unit.transfer.id,
  };
  await teachingValue(() => finishLearning(point, unit.transfer.id, localDay(), step.id !== unit.transfer.id));
  if (!ctx.signal.aborted) ctx.go(pinupPath(unit, step));
}
export function reportReceipt(ctx, element, page) {
  element.hidden = false;
  const name = page.paper_page != null ? 'notebook page ' + page.paper_page : 'loose sheet';
  element.replaceChildren(
    el('span', { role: 'status' }, 'Saved ' + name + '.'),
    link(ctx, 'View saved page', '/sketchbook/page/' + page.id, 'button')
  );
}
function referencePanel(ctx, unit, stage, article) {
  const asset = unit.assets.find((a) => a.id === stage.asset);
  const meta = unit.demos?.find((d) => d.id === stage.demo);
  if (!asset && !meta) return null;
  const panel = el('div', { class: 'easel-reference' }),
    frame = el('div', { class: 'easel-art' }),
    hide = button('Hide reference', hideImage);
  let hidden = false,
    zoom = 1;
  if (asset) frame.append(plate(unit, asset, ctx.settings, predictionPlate(unit, stage)));
  else if (meta)
    frame.append(
      el(
        'p',
        { class: 'reference-caption' },
        oriented(unit, meta.description, ctx.settings.leftHanded)
      )
    );
  function hideImage() {
    hidden = !hidden;
    frame.hidden = hidden;
    hide.textContent = hidden ? 'Show reference' : 'Hide reference';
    hide.setAttribute('aria-expanded', String(!hidden));
    const measure = article.querySelector('a[href^="/bench/measure?"]');
    if (measure) {
      const url = new URL(measure.href);
      if (hidden) url.searchParams.set('hidden', '1');
      else url.searchParams.delete('hidden');
      measure.setAttribute('href', url.pathname + url.search);
    }
  }
  function zoomBy(n) {
    if (!asset) return;
    zoom = Math.min(3, Math.max(1, zoom + n));
    frame.style.setProperty('--plate-width', 100 * zoom + '%');
  }
  function isolate() {
    if (hidden) hideImage();
    article.classList.toggle('isolated-reference');
    mode.textContent = article.classList.contains('isolated-reference')
      ? 'Return to step'
      : 'Reference view';
    mode.focus();
  }
  const mode = button('Reference view', isolate);
  if (asset)
    panel.append(
      frame,
      el(
        'div',
        { class: 'learning-actions' },
        hide,
        button('Zoom in', () => zoomBy(0.5)),
        button('Zoom out', () => zoomBy(-0.5)),
        mode
      )
    );
  if (meta) {
    const display = disclosure('Watch demonstration', el('div'));
    let loaded = false;
    const show = () => {
      if (!display.open) return;
      if (!loaded)
        loaded = loadDemo(
          ctx,
          display.lastElementChild,
          { unit, item: meta },
          Math.max(0, (stage.demo_still || 1) - 1)
        );
      return loaded;
    };
    display.addEventListener('toggle', show);
    panel.append(display);
    ctx.command('demo', async () => {
      display.open = true;
      await show();
      if (!ctx.signal.aborted) display.querySelector('.demo-player')?.focus();
    });
    if (!asset) {
      display.open = true;
      show();
    }
  }
  if (asset) {
    ctx.command('reference', isolate);
    ctx.command('hide-example', hideImage);
    ctx.command('zoom-in', () => zoomBy(0.5));
    ctx.command('zoom-out', () => zoomBy(-0.5));
  }
  return panel;
}
function moreLinks(ctx, unit, stage) {
  const suffix = '?lesson=' + encodeURIComponent(unit.id) + '&step=' + encodeURIComponent(stage.id);
  const items = [
    ['Technique library', '/techniques'],
    ['One-minute warm-up', '/warmup'],
    ['Measure a proportion', '/bench/measure' + suffix],
    ['Review this drawing', '/bench/review' + suffix],
  ];
  if (unit.topic === 'escher') items.push(['Tile preview', '/bench/tile' + suffix]);
  if (unit.topic === 'maps') items.push(['Terrain profile', '/bench/terrain' + suffix]);
  if (unit.topic === 'ui') items.push(['Paper screens', '/bench/paper' + suffix]);
  const related = ctx.pack.lessons.filter((l) => l.prerequisites.includes(unit.id));
  return disclosure(
    'More',
    el(
      'div',
      { class: 'learning-actions' },
      items.map(([label, path]) => link(ctx, label, path, 'button')),
      related.length > 0 &&
        link(
          ctx,
          'Use this skill',
          '/catalog/' + encodeURIComponent(unit.id) + '?related=1',
          'button'
        ),
      button('Print exercise card', () => printLesson(ctx, unit, stage)),
      button('Print lesson packet', () => printLesson(ctx, unit, stage, true)),
      unit.assets.filter((a) => a.path.endsWith('/brief.html') || a.path === 'brief.html').map((a) =>
        el('a', { class: 'button', href: unit.base + a.path, target: '_blank', rel: 'noopener' }, 'Open project brief')
      ),
      button('Print five-minute warm-up sheet', printWarmup)
    )
  );
}
export async function lessonPage(ctx, unit, stage, resume) {
  const index = unit.steps.indexOf(stage),
    independent = index < 0,
    count = unit.steps.length,
    label = stageLabel(stage);
  const same = resume?.lesson_id === unit.id && resume.exercise_id === stage.id;
  const point = {
    lesson_id: unit.id,
    version: unit.version,
    exercise_id: stage.id,
    ...(stage.repetitions
      ? {
          repetitions_done: same
            ? resume.repetitions_done || 0
            : drillCounts.get(unit.id + '/' + stage.id) || 0,
        }
      : {}),
  };
  const preview = Boolean(resume && (!same || resume.pinup_for));
  if (!resume) await teachingValue(() => updateSetting('resume', null, (current) => current || point));
  if (ctx.signal.aborted) return;
  const article = el('article', { class: 'learning-session' }),
    receipt = el('div', { class: 'save-receipt', hidden: true });
  const band = el(
    'nav',
    { class: 'lesson-band', 'aria-label': 'Lesson navigation' },
    link(ctx, 'All lessons', '/catalog/' + encodeURIComponent(unit.id)),
    el('span', {}, unit.title),
    link(ctx, 'Drawing help', '/help', 'lesson-help')
  );
  const instruction = el(
    'section',
    { class: 'lesson-instruction' },
    el('p', { class: 'eyebrow' }, label + (stage.minutes ? ' · ' + stage.minutes + ' min' : '')),
    el(
      'h1',
      {},
      oriented(
        unit,
        stage.headline || (independent ? 'Draw independently' : unit.title),
        ctx.settings.leftHanded
      )
    ),
    el('p', { class: 'drawing-prompt' }, linkedWords(ctx, unit, stage.prompt))
  );
  if (preview) instruction.append(button('Make this my active study', async () => {
    await teachingValue(() => setSetting('resume', point));
    if (!ctx.signal.aborted) ctx.refresh();
  }));
  instruction.append(kit(ctx.pack, unit, stage));
  const criterion = unit.criteria.find((c) => c.id === stage.criterion);
  if (criterion)
    instruction.append(
      el(
        'aside',
        { class: 'lesson-check' },
        el('h2', {}, 'Check your drawing'),
        el('p', {}, linkedWords(ctx, unit, criterion.prompt))
      )
    );
  if (stage.minutes) instruction.append(clock(ctx, unit, stage));
  if (stage.repetitions) instruction.append(tally(unit, stage, point));
  const paper = el('div', { class: 'easel-spread' }, instruction);
  const reference = referencePanel(ctx, unit, stage, article);
  if (reference) {
    reference.id = 'exercise-reference';
    reference.tabIndex = -1;
    const jump = button('View drawing reference', () => {
      reference.focus();
      reference.scrollIntoView({block:'start'});
    });
    jump.classList.add('phone-reference');
    instruction.querySelector('.drawing-prompt').after(jump);
    paper.append(reference);
  }
  else paper.classList.add('text-study');
  const nextLabel = independent
    ? 'Finish independent drawing'
    : index === count - 1
      ? 'Finish lesson'
      : stage.kind === 'example' && unit.steps[index + 1]?.kind === 'example'
        ? 'Next stage'
        : 'Next';
  async function move(step) {
    if (!preview) await teachingValue(() => updateSetting('resume', null, (prior) =>
      prior?.lesson_id === unit.id && prior.exercise_id === stage.id && !prior.pinup_for
        ? {lesson_id:unit.id, version:unit.version, exercise_id:step.id} : prior));
    if (!ctx.signal.aborted) ctx.go(lessonPath(unit, step));
  }
  const previous = () => index > 0 ? move(unit.steps[index-1]) : ctx.go('/catalog/' + unit.id);
  const next = () => index === count - 1 || independent ? finishSession(ctx, unit, stage) : move(unit.steps[index + 1]);
  const record = () => storageProblem() ? ctx.notify(storageProblem()) :
    openCapture(ctx, {
      lesson: unit,
      exercise: stage,
      onSaved: (page) => reportReceipt(ctx, receipt, page),
    });
  const more = moreLinks(ctx, unit, stage),
    across = () => {
      article.classList.toggle('across-desk');
      acrossBtn.textContent = article.classList.contains('across-desk')
        ? 'Return to full lesson'
        : 'Across the desk';
    };
  const acrossBtn = button('Across the desk', across);
  const captureBtn = button('Record drawing', record);
  if (storageProblem()) captureBtn.disabled = true;
  if (['example', 'reflection', 'error'].includes(stage.kind))
    more.lastElementChild.prepend(captureBtn);
  const stageSelect = el(
    'select',
    {
      'aria-label': 'Choose a lesson step',
      onchange: (e) =>
        move(e.target.value === unit.transfer.id ? unit.transfer : unit.steps.find((s) => s.id === e.target.value)),
    },
    [...unit.steps, unit.transfer].map((s, n) =>
      el(
        'option',
        { value: s.id, selected: s === stage },
        n === count ? 'Independent drawing' : n + 1 + '. ' + s.headline
      )
    )
  );
  const stepStrip = independent
    ? null
    : el(
        'div',
        { class: 'lesson-step-strip', 'aria-label': 'Step ' + (index + 1) + ' of ' + count },
        unit.steps.map((s, n) => {
          const a = link({ ...ctx, go: () => move(s) }, '', lessonPath(unit, s));
          a.setAttribute('aria-label', 'Step ' + (n + 1) + '. ' + s.headline);
          a.title = s.headline;
          a.dataset.state = n === index ? 'current' : n < index ? 'earlier' : 'later';
          if (n === index) a.setAttribute('aria-current', 'step');
          return a;
        })
      );
  const footer = el(
    'footer',
    { class: 'lesson-footer' },
    receipt,
    el(
      'div',
      { class: 'lesson-progress' },
      el('span', {}, independent ? 'Independent drawing' : 'Step ' + (index + 1) + ' of ' + count),
      stepStrip
    ),
    el(
      'div',
      { class: 'lesson-commands' },
      more,
      !['example', 'reflection', 'error'].includes(stage.kind) && captureBtn,
      acrossBtn,
      el(
        'div',
        { class: 'next-buttons' },
        button('Back', previous),
        button(nextLabel, next, true)
      )
    )
  );
  article.append(band, paper, footer, disclosure('Steps in this lesson', stageSelect));
  ctx.root.replaceChildren(article);
  function openMoreLink(command, selector) {
    const item = more.querySelector(selector);
    if (item) ctx.command(command, () => item.click());
  }
  openMoreLink('measure', 'a[href^="/bench/measure?"]');
  openMoreLink('review', 'a[href^="/bench/review?"]');
  openMoreLink(
    'lesson-tool',
    'a[href^="/bench/tile?"],a[href^="/bench/terrain?"],a[href^="/bench/paper?"]'
  );
  openMoreLink('use-skill', 'a[href*="?related=1"]');
  ctx.command('packet', () => printLesson(ctx, unit, stage, true));
  ctx.command('record', record);
  ctx.command('next', next);
  ctx.command('previous', previous);
  ctx.command('more', () => {
    more.open = !more.open;
    more.querySelector('summary').focus();
  });
  ctx.command('across-desk', across);
  ctx.command('print', () => printLesson(ctx, unit, stage));
  if (stage.kind === 'example' && unit.steps[index + 1]?.kind === 'example')
    ctx.command('play', next);
  if (stage.kind === 'example' && unit.steps[index - 1]?.kind === 'example')
    ctx.command('previous-example', previous);
  ctx.command('escape', () => {
    if (article.classList.contains('across-desk')) across();
    else if (article.classList.contains('isolated-reference'))
      article.querySelector('.easel-reference .learning-actions button:last-child').click();
    else if (more.open) more.open = false;
    else ctx.go('/catalog/' + unit.id);
  });
}
