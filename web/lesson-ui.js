import { localRoute } from './private-routes.js';
// Keep authored and learner text as text nodes; use links for navigable destinations.
export function el(tag, attrs = {}, ...children) {
  const node = document.createElement(tag);
  for (const [name, value] of Object.entries(attrs)) {
    if (value === undefined || value === null || value === false) continue;
    if (name === 'class') node.className = value;
    else if (name.startsWith('on')) node.addEventListener(name.slice(2), value);
    else node.setAttribute(name, value === true ? '' : String(value));
  }
  for (const child of children.flat(Infinity)) {
    if (child !== undefined && child !== null && child !== false) node.append(child);
  }
  return node;
}
export function button(label, fn, primary = false) {
  return el(
    'button',
    { type: 'button', class: primary ? 'button primary' : 'button', onclick: fn },
    label
  );
}
export function link(ctx, label, path, cls = '', options) {
  return el(
    'a',
    {
      href: localRoute(path),
      class: cls,
      onclick: (event) => {
        if (
          event.button === 0 &&
          !event.ctrlKey &&
          !event.metaKey &&
          !event.shiftKey &&
          !event.altKey
        ) {
          event.preventDefault();
          ctx.go(event.currentTarget.getAttribute('href'), options);
        }
      },
    },
    label
  );
}
export function disclosure(title, ...children) {
  return el('details', { class: 'learning-disclosure' }, el('summary', {}, title), ...children);
}
export function lessonPath(unit, stage = unit.steps[0]) {
  return '/lesson/' + encodeURIComponent(unit.id) + '/' + encodeURIComponent(stage.id);
}
export function oriented(unit, text, left) {
  return (left && unit.left_hand_text?.[text]) || text || '';
}
export function localDay(ms = Date.now()) {
  const day = new Date(ms);
  return Date.UTC(day.getFullYear(), day.getMonth(), day.getDate()) / 86400000 + 719163;
}
export function ordered(pack) {
  return pack.topics.flatMap((topic) => pack.lessons.filter((unit) => unit.topic === topic.id));
}
export function nextStudy(pack, finishes, preferredTopic) {
  const ready = ordered(pack).filter(
    (unit) =>
      finishes[unit.id] === undefined &&
      unit.prerequisites.every((id) => finishes[id] !== undefined)
  );
  return ready.find((unit) => unit.topic === preferredTopic) || ready[0];
}
export function stageLabel(stage) {
  return (
    {
      example: 'Worked example',
      practice: 'Practice',
      error: 'Look for the error',
      revision: 'Revision',
      self_check: 'Self-check',
      drill: 'Pencil drill',
      reflection: 'Reflection',
    }[stage.kind] || 'Independent drawing'
  );
}
export function searchLessons(pack, entries, topic, query) {
  const words = query.trim().toLowerCase().split(/\s+/).filter(Boolean);
  const aliases = { shading: ['values', 'sphere-light', 'side-light', 'hatching'], perspective: ['space', 'escher-stairs'], mug: ['mug'] };
  return entries.filter((l) => !topic || l.topic === topic).map((l) => {
    const primary = [l.id, l.title, ...l.skills].join(' ').toLowerCase();
    const subjects = [
      ...l.steps.map((step) => step.headline), l.transfer.prompt,
      ...pack.skills.filter((s) => l.skills.includes(s.id)).map((s) => s.title),
      ...l.assets.flatMap((a) => (a.glossary || []).flatMap((e) => [e.term, ...(e.aliases || [])])),
    ].join(' ').toLowerCase();
    const scores = words.map((w) => aliases[w]?.includes(l.id) || l.id === w ? 5 : primary.includes(w) ? 3 : subjects.includes(w) ? 1 : 0);
    return { lesson: l, score: scores.includes(0) ? -1 : scores.reduce((a,b) => a+b,0) };
  }).filter((r) => r.score >= 0).sort((a,b) => b.score-a.score).map((r) => r.lesson);
}
export function sessionLength(unit) {
  const visits = ['nature-return','nature-project'].includes(unit.id) ? 'Two visits to the same subject' : '';
  return [visits, timedPractice(unit) || 'Self-paced drawing'].filter(Boolean).join(' · ');
}
export function timedPractice(unit) {
  const seconds = unit.steps.reduce((sum, step) => {
    if (step.minutes > 0) return sum + step.minutes * 60;
    const prefix = step.prompt.trim().match(/^(\d+) (second|minute|hour)s? · /);
    const multiplier = { second: 1, minute: 60, hour: 3600 };
    return sum + (prefix ? Number(prefix[1]) * multiplier[prefix[2]] : 0);
  }, 0);
  if (!seconds) return '';
  const halves = Math.ceil(seconds / 30);
  const minutes = Math.floor(halves / 2);
  const duration = [
    minutes && minutes + (minutes === 1 ? ' minute' : ' minutes'),
    halves % 2 && '30 seconds',
  ].filter(Boolean).join(' ');
  return duration + ' of timed practice';
}
// Each interval has one invitation. A late attempt or skip settles the interval it falls in.
export function returnInvitation(pack, finishes, skips, pages, today, preferredTopic, practiceOnly) {
  return pack.lessons.map((unit) => {
    const finished = finishes[unit.id];
    const interval = [7, 3, 1].find((days) => today - finished >= days);
    if (!interval) return null;
    const due = finished + interval;
    const returned = pages.some((page) => page.lesson_id === unit.id &&
      page.exercise_id === unit.transfer.id && page.mode === 'independent' &&
      !practiceOnly(page) && localDay(page.captured_at_ms) >= due);
    return skips[unit.id] >= due || returned ? null : { unit, due };
  }).filter(Boolean).sort((a,b) => Number(b.unit.topic === preferredTopic) - Number(a.unit.topic === preferredTopic) || b.due-a.due)[0]?.unit;
}
export function dateLabel(ms) {
  return new Date(ms).toLocaleDateString(undefined, {
    month: 'short',
    day: 'numeric',
    year: 'numeric',
  });
}
export function pageLabel(page, pack) {
  return (
    page.caption ||
    (page.paper_page != null
      ? 'Notebook page ' + page.paper_page
      : (pack.lessons.find((l) => l.id === page.lesson_id)?.title || 'Drawing') +
        ' · ' +
        dateLabel(page.captured_at_ms))
  );
}
export function predictionPlate(unit, step) {
  const id = unit.id + '/' + step.id;
  if (id === 'marks/compare') return {
    path: 'art/match-question.png',
    description: 'Left, the target has visible paper grain between its strokes. Its edges fall between the upper and lower edges of the middle sample. Compare each midpoint with the measuring strip.',
  };
  if (id === 'escher-pivot/predict') return {
    path: 'art/pivot-question.png',
    description: 'The leaf tip is 13 grid units right and 47 up from the fixed cross. Predict its position after a clockwise quarter-turn.',
  };
  return null;
}
export function plate(unit, asset, settings, question) {
  const desc = (settings.leftHanded && asset.left_hand_description) || asset.description;
  const image = el('img', {
    src: unit.base + (question?.path || asset.path),
    alt: question?.description || desc, decoding: 'async',
    class: settings.leftHanded && asset.left_hand_description ? 'mirrored' : '',
  });
  const caption = el('figcaption', {}, question?.description || desc);
  let reveal;
  if (question) {
    reveal = button('Reveal interpretation', () => {
      const visible = reveal.getAttribute('aria-expanded') !== 'true';
      image.src = unit.base + (visible ? asset.path : question.path);
      image.alt = caption.textContent = visible ? desc : question.description;
      reveal.textContent = visible ? 'Try the comparison again' : 'Reveal interpretation';
      reveal.setAttribute('aria-expanded', String(visible));
    });
    reveal.setAttribute('aria-expanded','false');
  }
  return el(
    'figure',
    { class: 'learning-plate' },
    image, caption, reveal,
    disclosure(
      'Image credits',
      el('p', {}, asset.attribution),
      el('p', {}, asset.source),
      el('p', {}, asset.rights)
    )
  );
}
export function sessionKit(unit, step) {
  const prompt = step.prompt || '';
  const grades = [...new Set(prompt.match(/\b(?:[246]?[BH]|HB)\b/g) || [])];
  const supplies = [grades.length ? grades.join(', ') + ' pencil' + (grades.length > 1 ? 's' : '') : 'Pencil', 'A sheet of paper or sketchbook'];
  if (unit.id === 'mug') supplies.push('A mug or the provided reference image');
  else if (unit.id === 'escher-tile') supplies.push('Scrap paper square, scissors and tape for a sliding template');
  else if (unit.topic === 'nature') supplies.push('Your specimen or the provided field reference', 'A ruler or a marked strip of paper for scale');
  else if (unit.id === 'escher-pivot') supplies.push('Tracing paper or thin scrap paper');
  else if (/ruler|scale bar|measure.*cm/i.test(prompt)) supplies.push('Ruler or a marked strip of paper');
  return supplies;
}
export function kit(pack, unit, step) {
  return disclosure('For this exercise', el('ul', {}, sessionKit(unit, step).map((s) => el('li', {}, s))), fullKit(pack));
}
function fullKit(pack) {
  return disclosure(
    'Full studio kit',
    el(
      'dl',
      { class: 'kit-list' },
      (pack.kit || []).map((row) => [el('dt', {}, row.item), el('dd', {}, row.reason)])
    )
  );
}
export function linkedWords(ctx, unit, words) {
  const text = oriented(unit, words, ctx.settings.leftHanded);
  const terms = [];
  for (const lesson of ctx.pack.lessons)
    for (const asset of lesson.assets)
      for (const entry of asset.glossary || [])
        for (const term of [entry.term, ...(entry.aliases || [])])
          terms.push({ term, canonical: entry.term });
  const names = new Map(terms.map((t) => [t.term.toLowerCase(), t.canonical]));
  if (!names.size) return text;
  const alternatives = [...names.keys()]
    .sort((a, b) => b.length - a.length)
    .map((t) => t.replace(/[.*+?^${}()|[\]\\]/g, '\\$&'));
  const re = new RegExp('\\b(' + alternatives.join('|') + ')\\b', 'gi');
  const output = document.createDocumentFragment();
  let i = 0;
  // Link each term once so repeated words stay easy to read.
  const linked = new Set();
  for (const match of text.matchAll(re)) {
    const canonical = names.get(match[0].toLowerCase());
    if (linked.has(canonical)) continue;
    output.append(
      text.slice(i, match.index),
      link(ctx, match[0], '/techniques/glossary/' + encodeURIComponent(canonical), 'term-link')
    );
    linked.add(canonical);
    i = match.index + match[0].length;
  }
  output.append(text.slice(i));
  return output;
}

// Match native practice_match.cypher to observed work from another lesson and project.
export function practiceChoices(pack, pages, practiceOnly) {
  const matches = [];
  for (const project of pack.lessons.filter((l) => l.id.endsWith('-project'))) {
    for (const id of project.prerequisites) {
      const unit = pack.lessons.find((l) => l.id === id);
      if (!unit) continue;
      for (const skill of new Set(unit.criteria.map((c) => c.skill))) {
        const page = pages.find(
          (p) =>
            p.skill_id === skill &&
            p.lesson_id !== id &&
            p.project_id !== project.id &&
            p.judgment?.outcome === 'observed' &&
            !practiceOnly(p)
        );
        if (page) matches.push({ unit, project, page, skill });
      }
    }
  }
  matches.sort(
    (a, b) =>
      b.page.captured_at_ms - a.page.captured_at_ms ||
      a.unit.id.localeCompare(b.unit.id) ||
      a.skill.localeCompare(b.skill)
  );
  const seen = new Set();
  return matches.filter(({ unit }) => {
    if (seen.has(unit.id)) return false;
    seen.add(unit.id);
    return true;
  });
}
export function shortExercise(unit, skill) {
  const target = unit.steps.findLastIndex(
    (s) => s.kind === 'practice' && unit.criteria.find((c) => c.id === s.criterion)?.skill === skill
  );
  if (target < 0)
    return (
      unit.steps.find((s) => s.kind === 'drill') ||
      unit.steps.find((s) => s.kind === 'practice') ||
      unit.steps[0]
    );
  for (let i = target - 1; i >= 0 && unit.steps[i].kind !== 'practice'; i--) {
    if (unit.steps[i].kind === 'drill') return unit.steps[i];
  }
  return unit.steps[target];
}
export function pinupSuggestions(pack, unit, finishes) {
  const ready = (l) => l.prerequisites.every((id) => finishes[id] !== undefined);
  const successors = pack.lessons.filter((l) => l.prerequisites.includes(unit.id) && ready(l));
  const cards = [],
    seen = new Set([unit.id]);
  function add(l, label, body) {
    if (l && !seen.has(l.id) && ready(l)) {
      cards.push({ unit: l, label, body });
      seen.add(l.id);
    }
  }
  const prefixes = {
    escher: 'escher-',
    'interface design': 'ui-',
    cartography: 'maps-',
    'nature journaling': 'nature-',
  };
  for (const step of unit.steps.filter((s) => s.kind === 'reflection')) {
    for (const sentence of step.prompt.match(/[^.!?]+[.!?]?/g) || []) {
      const match = sentence.trim().match(/^For ([^,]+), (.+)$/);
      if (!match) continue;
      const prefix = prefixes[match[1].toLowerCase()];
      if (prefix)
        add(
          successors.find((l) => l.id.startsWith(prefix) && !seen.has(l.id)),
          match[1],
          match[2]
        );
    }
  }
  if (cards.length >= 3) return cards;
  const all = ordered(pack),
    start = all.indexOf(unit) + 1,
    rotated = [...all.slice(start), ...all.slice(0, start)];
  for (const l of successors) if (cards.length < 3) add(l, 'Build on this lesson');
  for (const l of rotated.filter((l) => l.skills.some((id) => unit.skills.includes(id))))
    if (cards.length < 3) add(l, 'Practise the same skill');
  for (const l of rotated) if (cards.length < 3) add(l, 'Explore another lesson');
  return cards;
}
