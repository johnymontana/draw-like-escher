import { storageProblem, teachingValue } from './storage-availability.js';
import {
  evidence,
  getPhoto,
  getSetting,
  isPracticeOnly,
  listPages,
  setSetting,
  updateSetting,
} from './library-store.js';
import { openCapture } from './library.js';
import {
  button,
  dateLabel,
  disclosure,
  el,
  lessonPath,
  link,
  localDay,
  nextStudy,
  ordered,
  pageLabel,
  pinupSuggestions,
  practiceChoices,
  shortExercise,
  timedPractice,
} from './lesson-ui.js';
import { lessonPage, pinupPath, reportReceipt } from './lesson-session.js';
import { referencePage } from './lesson-reference.js';
import { printCatalog } from './lesson-print.js';

function navPage(ctx, page) {
  return link(ctx, pageLabel(page, ctx.pack), '/sketchbook/page/' + encodeURIComponent(page.id));
}
function currentUnit(pack, resume) {
  const lesson = pack.lessons.find((l) => l.id === resume?.lesson_id);
  const exercise =
    lesson && [...lesson.steps, lesson.transfer].find((s) => s.id === resume.exercise_id);
  return exercise ? { lesson, exercise, pinup: resume.pinup_for === lesson.transfer.id } : null;
}
function uriFor(place) {
  return place.pinup
    ? pinupPath(place.lesson, place.exercise)
    : lessonPath(place.lesson, place.exercise);
}
function resumeWords(place) {
  const n = place.lesson.steps.indexOf(place.exercise);
  return place.pinup
    ? 'View session pin-up'
    : n < 0
      ? 'Resume independent drawing'
      : 'Resume at step ' + (n + 1);
}
function nextPrompt(ctx, unit, suggested) {
  if (!suggested) return link(ctx, 'Choose a lesson', '/catalog', 'button primary');
  return link(
    ctx,
    suggested === unit ? 'Start guided lesson' : 'Start next study',
    lessonPath(suggested),
    'button primary'
  );
}
function skillNames(pack, unit) {
  return unit.skills.map((id) => pack.skills.find((s) => s.id === id)?.title || id).join(' · ');
}
function firstImage(unit) {
  return unit.assets.find((a) => a.id === unit.steps[0]?.asset) || unit.assets[0];
}
function thumb(unit) {
  const a = firstImage(unit);
  return a
    ? el('img', {
        src: unit.base + a.path,
        alt: '',
        loading: 'lazy',
        class: 'study-thumb',
        decoding: 'async',
      })
    : null;
}
function dueLessons(ctx, finishes, skips, pages) {
  const now = localDay();
  return ctx.pack.lessons.filter((l) => {
    const gap = now - finishes[l.id];
    return (
      [1, 3, 7].includes(gap) &&
      skips[l.id] !== now &&
      !pages.some(
        (p) =>
          p.lesson_id === l.id &&
          p.exercise_id === l.transfer.id &&
          p.mode === 'independent' &&
          !isPracticeOnly(p, ctx.pack) &&
          localDay(p.captured_at_ms) === now
      )
    );
  });
}
function practicePanel(ctx, finishes, pages, skips) {
  const due = dueLessons(ctx, finishes, skips, pages),
    today = localDay();
  const panel = disclosure('Other practice');
  for (const unit of due)
    panel.append(
      el(
        'article',
        { class: 'practice-option' },
        el('h3', {}, 'Draw from memory · ' + unit.title),
        el(
          'p',
          {},
          'It has been ' +
            (today - finishes[unit.id]) +
            ' days since you finished this sequence. Try its independent subject before looking at the examples.'
        ),
        el(
          'div',
          { class: 'learning-actions' },
          link(ctx, 'Draw from memory', lessonPath(unit, unit.transfer), 'button'),
          button('Skip today', async () => {
            await updateSetting('skippedReturns', {}, (old) => ({ ...old, [unit.id]: today }));
            ctx.refresh();
          })
        )
      )
    );
  const eligible = pages.find(
    (p) =>
      Date.now() - p.captured_at_ms >= 7 * 86400000 &&
      !isPracticeOnly(p, ctx.pack) &&
      ctx.pack.lessons.some((l) => l.id === p.lesson_id)
  );
  if (eligible) {
    const unit = ctx.pack.lessons.find((l) => l.id === eligible.lesson_id);
    panel.append(
      el(
        'article',
        { class: 'practice-option' },
        el('h3', {}, 'Revisit an earlier drawing'),
        el('p', {}, pageLabel(eligible, ctx.pack) + ' · ' + dateLabel(eligible.captured_at_ms)),
        el(
          'div',
          { class: 'learning-actions' },
          link(ctx, 'Try the independent prompt again', lessonPath(unit, unit.transfer), 'button'),
          navPage(ctx, eligible)
        )
      )
    );
  }
  const options = practiceChoices(ctx.pack, pages, (p) => isPracticeOnly(p, ctx.pack));
  const study = el('article', { class: 'practice-option' });
  let index = 0;
  function drawChoice() {
    const match = options[index],
      page = match?.page || pages[0];
    const unit =
      match?.unit || ctx.pack.lessons.find((l) => l.id === page?.lesson_id) || ctx.pack.lessons[0];
    const prompt = page ? shortExercise(unit, match?.skill || page.skill_id) : unit.steps[0];
    const name = page ? pageLabel(page, ctx.pack) : '';
    const reason = match
      ? 'Use the skill from “' + name + '” again before “' + match.project.title + '”.'
      : page
        ? 'Return to the skill on “' + name + '”. Draw another attempt and compare the two.'
        : 'Start with a drawing from life. Keep your first sketch so you can compare it with your revision.';
    study.replaceChildren(
      el('h3', {}, prompt.headline),
      el('p', {}, reason),
      (match?.page.judgment.observation && el('blockquote', {}, match.page.judgment.observation)) ||
        '',
      el(
        'div',
        { class: 'learning-actions' },
        link(ctx, 'Start this practice', lessonPath(unit, prompt), 'button'),
        page && navPage(ctx, page),
        match && link(ctx, 'Open the project', lessonPath(match.project), 'button'),
        options.length > 0 &&
          button('Show another choice', () => {
            index = (index + 1) % (options.length + 1);
            drawChoice();
          }),
        link(ctx, 'One-minute warm-up', '/warmup', 'button')
      )
    );
  }
  drawChoice();
  panel.append(study);
  return panel;
}
async function desk(ctx, place, finishes, pages) {
  const skips = await teachingValue(() => getSetting('skippedReturns', {}), {});
  if (ctx.signal.aborted) return;
  const first = ctx.pack.lessons[0],
    suggested = nextStudy(ctx.pack, finishes);
  const unit = place?.pinup ? suggested || place.lesson : place?.lesson || first,
    s = place && !place.pinup ? place.exercise : unit.steps[0];
  const wall = el(
    'article',
    { class: 'learning-desk' },
    el(
      'div',
      { class: 'desk-heading' },
      el('p', { class: 'eyebrow' }, 'Drawing studio'),
      el('h1', {}, 'Your desk')
    ),
    el(
      'section',
      { class: 'desk-hero' },
      el(
        'div',
        {},
        el('p', { class: 'eyebrow' }, place?.pinup ? 'Your next study' : 'At your easel'),
        el('h2', {}, unit.title),
        el('p', { class: 'desk-prompt' }, s.headline || s.prompt),
        el(
          'div',
          { class: 'learning-actions' },
          place?.pinup
            ? nextPrompt(ctx, place.lesson, suggested)
            : link(
                ctx,
                place
                  ? place.exercise === unit.transfer
                    ? 'Resume independent drawing'
                    : 'Continue lesson'
                  : 'Start drawing',
                lessonPath(unit, s),
                'button primary'
              ),
          place?.pinup
            ? link(ctx, 'View session pin-up', uriFor(place))
            : link(ctx, 'All lessons', '/catalog')
        )
      ),
      thumb(unit)
    ),
    practicePanel(ctx, finishes, pages, skips)
  );
  if (pages.length)
    wall.append(
      el(
        'section',
        { class: 'recent-pages' },
        el('h2', {}, 'Recent drawings'),
        el(
          'ul',
          {},
          pages
            .slice(0, 3)
            .map((p) => el('li', {}, navPage(ctx, p), el('small', {}, dateLabel(p.captured_at_ms))))
        ),
        link(ctx, 'Open sketchbook', '/sketchbook')
      )
    );
  ctx.root.replaceChildren(wall);
}
function catalog(ctx, place, finishes, pages) {
  const pack = ctx.pack,
    order = ordered(pack),
    suggested = nextStudy(pack, finishes);
  const levels = new Map();
  const skills = evidence(pages, (page) => isPracticeOnly(page, pack));
  // A lesson may teach several skills. Apply the strongest qualifying level last.
  for (const [key, label] of [
    ['practiced', 'Practiced'],
    ['independent', 'Used independently'],
    ['across', 'Used across projects'],
  ]) {
    for (const skill of skills.values()) {
      for (const page of skill[key]) levels.set(page.lesson_id, label);
    }
  }
  let selected =
    pack.lessons.find((l) => l.id === ctx.route[1]) ||
    (place?.pinup ? suggested : place?.lesson) ||
    order[0];
  const source = selected,
    related = ctx.query.get('related') === '1';
  let entries = related ? order.filter((l) => l.prerequisites.includes(source.id)) : order;
  const trail = [];
  if (related && entries.length) selected = entries[0];
  const screen = el('article', { class: 'learning-catalog' }),
    picker = el('nav', { 'aria-label': 'Lessons by topic', class: 'catalog-list' }),
    detail = el('section', { class: 'catalog-detail', 'aria-label': 'Selected lesson' }),
    launch = button('', () => ctx.go(primaryPath()), true),
    selectedLabel = el('strong', {});
  const scope = el(
    'select',
    { 'aria-label': 'Filter by topic' },
    el('option', { value: '' }, 'All topics'),
    pack.topics.map((t) => el('option', { value: t.id }, t.title))
  );
  const search = el('input', {
    type: 'search',
    placeholder: 'Find a lesson',
    'aria-label': 'Find a lesson',
  });
  function isCurrent() {
    return place?.lesson === selected;
  }
  function launchLabel() {
    if (isCurrent() && place.pinup && suggested === selected) return 'Start guided lesson';
    return isCurrent()
      ? resumeWords(place)
      : finishes[selected.id] !== undefined
        ? 'Start lesson again'
        : 'Start lesson';
  }
  function primaryPath() {
    return isCurrent() && !(place.pinup && suggested === selected)
      ? uriFor(place)
      : lessonPath(selected);
  }
  function choose(unit, focus = false, remember = true) {
    if (remember && selected !== unit) trail.push(selected);
    selected = unit;
    drawDetail();
    for (const row of picker.querySelectorAll('[data-lesson]')) {
      if (row.dataset.lesson === unit.id) {
        row.setAttribute('aria-current', 'true');
        if (focus) row.focus();
      } else row.removeAttribute('aria-current');
    }
  }
  function drawList() {
    const needle = search.value.trim().toLowerCase();
    const visible = entries.filter(
      (l) =>
        (!scope.value || l.topic === scope.value) &&
        [l.title, skillNames(pack, l)].join(' ').toLowerCase().includes(needle)
    );
    const groups = pack.topics
      .map((t) => {
        const list = visible.filter((l) => l.topic === t.id);
        return list.length
          ? el(
              'section',
              {},
              el('h2', {}, t.title),
              list.map((l) => {
                const b = button(l.title, () => choose(l));
                b.dataset.lesson = l.id;
                const note =
                  l === suggested
                    ? 'Suggested next'
                    : finishes[l.id] !== undefined
                      ? 'Guided sequence finished'
                      : '';
                if (note) b.append(el('small', {}, note));
                return b;
              })
            )
          : null;
      })
      .filter(Boolean);
    picker.replaceChildren(
      ...(groups.length ? groups : [el('p', {}, 'No lessons match your search.')])
    );
    if (!visible.includes(selected) && visible.length) selected = visible[0];
    if (visible.length) choose(selected);
    detail.hidden = launch.hidden = selectedLabel.hidden = !visible.length;
  }
  function drawDetail() {
    const index = selected.steps.findIndex((s) => s.kind === 'example'),
      followed = pack.lessons.filter((l) => l.prerequisites.includes(selected.id)),
      records = pages.filter((p) => p.lesson_id === selected.id),
      topic = pack.topics.find((t) => t.id === selected.topic);
    const secondary = el('div', { class: 'learning-actions' });
    if (isCurrent() && place.pinup && suggested === selected)
      secondary.append(link(ctx, 'Return to pin-up', uriFor(place), 'button'));
    if (isCurrent() && launchLabel() !== 'Start guided lesson')
      secondary.append(link(ctx, 'Restart from step 1', lessonPath(selected), 'button'));
    if (!(isCurrent() && !place.pinup && place.exercise === selected.transfer))
      secondary.append(
        link(ctx, 'Independent prompt', lessonPath(selected, selected.transfer), 'button')
      );
    if (index > 0)
      secondary.append(
        link(ctx, 'Worked example', lessonPath(selected, selected.steps[index]), 'button')
      );
    if (followed.length)
      secondary.append(
        link(
          ctx,
          'Use this skill',
          '/catalog/' + encodeURIComponent(selected.id) + '?related=1',
          'button'
        )
      );
    launch.textContent = launchLabel();
    selectedLabel.textContent = selected.title;
    detail.replaceChildren(
      el('p', { class: 'eyebrow' }, topic?.title || 'Lesson'),
      el('h2', {}, selected.title),
      thumb(selected) || '',
      el('p', {}, skillNames(pack, selected)),
      el(
        'p',
        { class: 'muted' },
        [
          selected.steps.length + ' guided steps',
          timedPractice(selected),
          records.length === 1 ? '1 saved drawing' : records.length + ' saved drawings',
          records.length && 'Last drawn ' + dateLabel(records[0].captured_at_ms),
          levels.get(selected.id),
        ].filter(Boolean).join(' · ')
      ),
      el('p', {}, selected.steps[0].headline),
      secondary
    );
    if (selected.prerequisites.length)
      detail.append(
        el(
          'div',
          { class: 'prior-lessons' },
          el('h3', {}, 'Earlier lessons'),
          selected.prerequisites.map((id) => {
            const unit = pack.lessons.find((l) => l.id === id);
            return unit ? link(ctx, unit.title, '/catalog/' + encodeURIComponent(id)) : null;
          })
        )
      );
  }
  search.addEventListener('input', drawList);
  scope.addEventListener('change', drawList);
  function move(direction) {
    const rows = [...picker.querySelectorAll('[data-lesson]')],
      i = rows.findIndex((b) => b.dataset.lesson === selected.id);
    const row = rows[Math.max(0, Math.min(rows.length - 1, i + direction))];
    if (row)
      choose(
        pack.lessons.find((l) => l.id === row.dataset.lesson),
        true
      );
  }
  picker.addEventListener('keydown', (e) => {
    if (!['ArrowDown', 'ArrowUp', 'Enter'].includes(e.key)) return;
    e.preventDefault();
    e.stopPropagation();
    if (e.key === 'Enter') ctx.go(primaryPath());
    else move(e.key === 'ArrowDown' ? 1 : -1);
  });
  const onSelection = (fn) => () => {
    if (!detail.hidden) return fn();
  };
  const prerequisite = (n) => {
    const id = selected.prerequisites[n];
    if (id) ctx.go('/catalog/' + encodeURIComponent(id));
  };
  ctx.command(
    'launch',
    onSelection(() => ctx.go(primaryPath()))
  );
  ctx.command('select-up', () => move(-1));
  ctx.command('select-down', () => move(1));
  ctx.command(
    'independent',
    onSelection(() => ctx.go(lessonPath(selected, selected.transfer)))
  );
  ctx.command(
    'worked-example',
    onSelection(() =>
      ctx.go(
        lessonPath(selected, selected.steps.find((s) => s.kind === 'example') || selected.steps[0])
      )
    )
  );
  ctx.command(
    'prerequisite',
    onSelection(() => prerequisite(0))
  );
  for (let i = 0; i < 9; i++)
    ctx.command(
      'prerequisite-' + (i + 1),
      onSelection(() => prerequisite(i))
    );
  ctx.command(
    'use-skill',
    onSelection(() => {
      if (pack.lessons.some((l) => l.prerequisites.includes(selected.id)))
        ctx.go('/catalog/' + encodeURIComponent(selected.id) + '?related=1');
    })
  );
  ctx.command('catalog-back', () => {
    if (trail.length) choose(trail.pop(), true, false);
    else ctx.back();
  });
  screen.append(
    el(
      'div',
      { class: 'lesson-band' },
      link(ctx, 'Desk', '/desk'),
      link(ctx, 'Drawing troubleshooting', '/help?from=catalog'),
      button('Print lesson list', () => printCatalog(ctx))
    ),
    el('p', { class: 'eyebrow' }, related ? 'Use this skill' : 'Curriculum'),
    el('h1', {}, related ? 'After ' + source.title : 'Your lessons'),
    (related && link(ctx, 'All lessons', '/catalog')) || '',
    el('div', { class: 'catalog-filters' }, search, scope),
    el('div', { class: 'catalog-launch' }, selectedLabel, launch),
    el('div', { class: 'catalog-columns' }, picker, detail)
  );
  drawList();
  ctx.root.replaceChildren(screen);
  ctx.command('print', () => printCatalog(ctx));
}
async function pinup(ctx, unit, stage, finishes, pages) {
  const mine = pages.filter((p) => p.lesson_id === unit.id),
    today = mine.length ? localDay(mine[0].captured_at_ms) : null;
  const session = mine.filter((p) => localDay(p.captured_at_ms) === today).reverse(),
    suggested = nextStudy(ctx.pack, finishes),
    receipt = el('div', { class: 'save-receipt', hidden: true });
  const point = {
    lesson_id: unit.id,
    version: unit.version,
    exercise_id: stage.id,
    pinup_for: unit.transfer.id,
  };
  // Deep links can show a session summary; guided completion is earned only through Finish.
  await teachingValue(() => setSetting('resume', point));
  if (ctx.signal.aborted) return;
  const alternatives = pinupSuggestions(ctx.pack, unit, finishes);
  const origin =
    stage === unit.transfer
      ? 'Independent session finished'
      : finishes[unit.id] !== undefined
        ? 'Guided sequence finished'
        : 'Session pin-up';
  const heading = el('h2', {}),
    drawings = el('ul', { class: 'session-drawings' });
  function drawWall(rows) {
    heading.textContent = rows.length
      ? 'Your session drawings'
      : 'Keep today’s page. Write the date and page number on it, then record your drawing.';
    drawings.replaceChildren(
      ...rows.map((p) => {
        const row = navPage(ctx, p);
        if (p.media)
          getPhoto(p)
            .then((blob) => {
              if (ctx.signal.aborted || !row.isConnected || !blob) return;
              const url = URL.createObjectURL(blob),
                image = el('img', { alt: '', src: url });
              function release() {
                URL.revokeObjectURL(url);
                ctx.signal.removeEventListener('abort', release);
              }
              image.addEventListener('load', release, { once: true });
              image.addEventListener('error', release, { once: true });
              ctx.signal.addEventListener('abort', release, { once: true });
              row.prepend(image);
            })
            .catch(() => {});
        return el('li', {}, row);
      })
    );
  }
  let displayed = session;
  const record = () => storageProblem() ? ctx.notify(storageProblem()) :
    openCapture(ctx, {
      lesson: unit,
      exercise: stage,
      onSaved: (page) => {
        const day = localDay(page.captured_at_ms);
        displayed = [
          ...displayed.filter((p) => p.id !== page.id && localDay(p.captured_at_ms) === day),
          page,
        ];
        drawWall(displayed);
        reportReceipt(ctx, receipt, page);
      },
    });
  drawWall(displayed);
  ctx.root.replaceChildren(
    el(
      'article',
      { class: 'learning-pinup' },
      el('p', { class: 'eyebrow' }, origin),
      el('h1', {}, unit.title),
      el('p', { class: 'muted' }, 'Study focus · ' + skillNames(ctx.pack, unit)),
      suggested
        ? el(
            'section',
            { class: 'next-study' },
            el('h2', {}, 'Next study · ' + suggested.title),
            el('p', {}, suggested.steps[0].headline),
            nextPrompt(ctx, unit, suggested)
          )
        : nextPrompt(ctx, unit, null),
      el(
        'section',
        { class: 'pinup-wall' },
        heading,
        drawings,
        receipt,
        button('Record drawing', record)
      ),
      disclosure(
        'Explore other studies',
        el(
          'div',
          { class: 'term-list' },
          alternatives.map((card) =>
            el(
              'div',
              {},
              el('small', {}, card.label),
              link(ctx, card.unit.title, lessonPath(card.unit)),
              card.body && el('p', {}, card.body)
            )
          ),
          link(ctx, 'Independent prompt', lessonPath(unit, unit.transfer)),
          link(ctx, 'All lessons', '/catalog')
        )
      ),
      link(ctx, 'Return to Desk', '/desk')
    )
  );
  ctx.command('record', record);
}
export async function renderLearning(ctx) {
  const [resume, allFinishes, exerciseIds, pages] = await Promise.all([
    teachingValue(() => getSetting('resume', null), null),
    teachingValue(() => getSetting('finishes', {}), {}),
    teachingValue(() => getSetting('finishExercises', {}), {}),
    teachingValue(listPages, []),
  ]);
  const finishes = Object.fromEntries(
    Object.entries(allFinishes).filter(([id]) =>
      ctx.pack.lessons.some(
        (l) => l.id === id && (!exerciseIds[id] || exerciseIds[id] === l.transfer.id)
      )
    )
  );
  if (ctx.signal.aborted) return;
  const place = currentUnit(ctx.pack, resume),
    [screen, id, exercise] = ctx.route;
  if (screen === 'desk') return desk(ctx, place, finishes, pages);
  if (screen === 'catalog') return catalog(ctx, place, finishes, pages);
  if (['help', 'techniques', 'warmup'].includes(screen)) return referencePage(ctx, resume);
  const unit = id ? ctx.pack.lessons.find((l) => l.id === id) : ctx.pack.lessons[0];
  const stage =
    unit &&
    (exercise ? [...unit.steps, unit.transfer].find((s) => s.id === exercise) : unit.steps[0]);
  if (!unit || !stage) {
    ctx.root.replaceChildren(
      el(
        'section',
        {},
        el('h1', {}, 'This exercise is unavailable'),
        link(ctx, 'Find a lesson', '/catalog', 'button primary')
      )
    );
    return;
  }
  if (screen === 'pinup') return pinup(ctx, unit, stage, finishes, pages);
  return lessonPage(ctx, unit, stage, resume);
}
