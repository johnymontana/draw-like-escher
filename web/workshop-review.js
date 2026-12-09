import {
  el,
  button,
  action,
  row,
  group,
  label,
  mount,
  asDataUrl,
  download,
  resourceUrl,
  titleOf,
  studyContext,
} from './workshop-dom.js';
import { getPage, getPhoto, listPages, getSetting, updateSetting } from './library-store.js';

const workshopKey = {
  'escher-tile': 'shared-contour',
  'escher-edge': 'shared-contour',
  'ui-hierarchy': 'first-action',
  'maps-legend': 'route-legibility',
  'maps-landmarks': 'route-legibility',
  'nature-specimens': 'field-evidence',
  'nature-observe': 'field-evidence',
};
const packetKey = 'reviewExchange';
const validHash = (x) => typeof x === 'string' && /^[a-f0-9]{64}$/.test(x);
const words = (x) => typeof x === 'string' && x.trim().length > 0 && x.length <= 16384;
export function matchedResult(packet, pending) {
  if (
    !packet ||
    !pending ||
    packet.format !== 'drawing-studio.review-result/1' ||
    packet.request_id !== pending.id
  )
    throw new Error('Choose the result from the request for this drawing.');
  const r = packet.result;
  if (!r || !['authored', 'clearer', 'feedback'].includes(r.kind))
    throw new Error('Unrecognized studio review.');
  if (r.kind === 'feedback') {
    if (
      !r.advice ||
      ![r.advice.observation, r.advice.experiment, r.advice.check, r.model].every(words) ||
      ![r.weights_hash, r.projector_hash].every(validHash)
    )
      throw new Error('The feedback is missing its model identity or observation.');
  } else if (!words(r.message)) throw new Error('The result is missing its advice.');
  return r;
}

export async function review(ctx) {
  const pid = ctx.query.get('page'),
    page = pid && (await getPage(pid)),
    eid = ctx.query.get('earlier'),
    earlier = eid && (await getPage(eid));
  if (ctx.signal.aborted) return;
  if ((pid && !page) || (eid && !earlier)) {
    mount(ctx, 'Drawing unavailable', 'Open this drawing from its sketchbook.');
    return;
  }
  const eligiblePair =
    !earlier ||
    (page &&
      earlier.id !== page.id &&
      earlier.skill_id === page.skill_id &&
      earlier.captured_at_ms <= page.captured_at_ms);
  if (!eligiblePair) {
    mount(
      ctx,
      'Choose a comparison',
      'Use the Light table to choose earlier and later drawings that share a skill.'
    );
    return;
  }
  const { lesson: l, step, current } = studyContext(ctx.pack, ctx.query, page);
  if (!l && !page) {
    mount(ctx, 'Choose a study', 'Open the drawing review from a lesson or a saved drawing.');
    return;
  }
  const lessonId = page?.lesson_id || l.id;
  const criterion =
    page?.criterion_prompt ||
    l.criteria.find((c) => c.id === step?.criterion)?.prompt ||
    l.criteria[0]?.prompt ||
    l.transfer.prompt;
  const host = mount(
    ctx,
    earlier ? 'Review a revision' : 'Review this drawing',
    l?.title || lessonId
  );
  const paperTest =
    ctx.pack.reviewChecks?.[workshopKey[lessonId]] ||
    'Point to a visible mark. Name one change to try on a fresh piece of paper.';
  host.append(
    group(
      'Check on paper',
      el('p', {}, criterion),
      el(
        'p',
        {},
        earlier
          ? 'Compare the same location on both drawings. Point to a mark that supports your observation.'
          : paperTest
      )
    )
  );
  if (page) {
    host.append(
      el(
        'p',
        {},
        (page.criterion_label || page.criterion_id) +
          ' · ' +
          page.judgment.source +
          ' · ' +
          page.judgment.outcome
      )
    );
    for (const check of page.supporting_checks || []) {
      host.append(
        el(
          'p',
          {},
          check.criterion_label +
            ' · ' +
            check.criterion_prompt +
            ' · ' +
            check.judgment.outcome +
            (check.judgment.observation ? ' · ' + check.judgment.observation : '')
        )
      );
    }
  }
  if (page)
    host.append(
      button('Open saved drawing', () => ctx.go('/sketchbook/page/' + encodeURIComponent(page.id)))
    );
  if (lessonId !== 'mug' && !workshopKey[lessonId] && !earlier) return;
  const pairKey = [
    page?.id || lessonId,
    earlier?.id || 'subject',
    page?.criterion_id || step?.id || 'lesson',
  ].join('/');
  let pending = (await getSetting(packetKey, {}))[pairKey],
    response = pending?.response || null;
  const initialPhoto = page?.media ? await getPhoto(page) : null,
    priorPhoto = earlier?.media ? await getPhoto(earlier) : null;
  if (ctx.signal.aborted) return;
  const panel = el(
    'details',
    { class: 'ws-panel' },
    el('summary', {}, 'Optional local model review')
  );
  const ownFile = el('input', { type: 'file', accept: 'image/jpeg,image/png' }),
    refFile = el('input', { type: 'file', accept: 'image/jpeg,image/png' });
  const intent = el('textarea', {
    rows: 2,
    maxlength: 1800,
    placeholder: earlier
      ? 'What changed between the two drawings?'
      : 'What would you like to inspect?',
  });
  if (pending) intent.value = pending.intent;
  const status = el('p', { role: 'status' }),
    kept = group('Kept suggestions'),
    result = el('div');
  const drawingInfo = initialPhoto
    ? 'Use this saved drawing or select a different crop.'
    : 'Choose a JPEG or PNG of the drawing.';
  panel.append(
    el(
      'p',
      {},
      'Move a review request to the Drawing Studio app on your own computer. It uses your installed model pack and returns a small result file. Your selected pictures stay in local files.'
    ),
    label(drawingInfo, ownFile),
    label(earlier ? 'Earlier drawing for comparison' : 'Matching reference (optional)', refFile),
    label(earlier ? 'Your observation' : 'Your intent', intent)
  );
  if (initialPhoto)
    panel.append(
      el('img', {
        src: resourceUrl(initialPhoto, ctx.signal),
        class: 'ws-review-photo',
        alt: 'Drawing selected for local review',
      })
    );
  if (priorPhoto)
    panel.append(el('p', {}, 'Earlier saved photograph selected as the comparison reference.'));
  const ref =
      (!page || current) &&
      l?.assets.find((a) => a.id === 'compare' && /\.(png|jpe?g)$/i.test(a.path)),
    useReference = el('input', { type: 'checkbox' });
  if (ref && !earlier)
    panel.append(label('Include the lesson’s comparison reference', useReference));
  const localFile = el('input', { type: 'file', accept: 'application/json,.json' });
  const template =
    'drawing-studio --review-exchange drawing-request.json /path/to/vision-pack.json drawing-result.json';
  const exportBtn = action('Download review request', async () => {
    exportBtn.disabled = true;
    status.textContent = 'Preparing local files…';
    try {
      const own = ownFile.files[0] || initialPhoto;
      let reference = refFile.files[0] || priorPhoto;
      if (!reference && ref && !earlier && useReference.checked) {
        const r = await fetch(l.base + ref.path, { signal: ctx.signal });
        if (!r.ok) throw new Error('The lesson reference is unavailable.');
        reference = await r.blob();
      }
      if (!own) throw new Error('Choose a photograph of your drawing.');
      if (earlier && (!reference || !intent.value.trim()))
        throw new Error('Choose both drawings and describe what changed first.');
      for (const file of [own, reference].filter(Boolean))
        if (!['image/png', 'image/jpeg'].includes(file.type) || file.size > 24 * 1024 * 1024)
          throw new Error('Choose a PNG or JPEG no larger than 24 MiB.');
      const request_id = crypto.randomUUID(),
        text = intent.value.trim();
      const packet = {
        format: 'drawing-studio.review-request/1',
        request_id,
        lesson: lessonId,
        criterion,
        intent: text,
        role: earlier ? 'earlier' : 'subject',
        drawing: await asDataUrl(own),
        reference: reference ? await asDataUrl(reference) : null,
      };
      const state = { id: request_id, intent: text, reference: Boolean(reference) };
      await updateSetting(packetKey, {}, (prev) => ({ ...prev, [pairKey]: state }));
      pending = state;
      response = null;
      result.replaceChildren();
      download(
        new Blob([JSON.stringify(packet)], { type: 'application/json' }),
        'drawing-request.json'
      );
      status.textContent =
        'Request saved. Run the local command, then choose the resulting JSON file.';
    } catch (e) {
      status.textContent = e.message;
    } finally {
      exportBtn.disabled = false;
    }
  });
  panel.append(
    exportBtn,
    el(
      'p',
      {},
      'With the desktop app and a configured vision runner, run this command in the download folder.'
    ),
    el('pre', {}, template),
    label('Open local result', localFile),
    status,
    result
  );
  host.append(panel);
  if (page) host.append(kept);
  async function renderKept() {
    if (!page) return;
    const saved = (await getSetting('coachReviews', [])).filter((r) => r.attempt === page.id);
    const links = await getSetting('coachRevisions', {}),
      all = await listPages();
    if (ctx.signal.aborted) return;
    kept.replaceChildren(el('h2', {}, 'Kept suggestions'));
    if (!saved.length)
      kept.append(el('p', {}, 'Suggestions you keep with this drawing appear here.'));
    for (const r of saved) {
      const revisions = all.filter(
        (p) =>
          p.id !== page.id &&
          p.captured_at_ms >= page.captured_at_ms &&
          p.lesson_id === page.lesson_id &&
          p.skill_id === page.skill_id &&
          p.criterion_id === page.criterion_id &&
          p.criterion_prompt === page.criterion_prompt
      );
      const entry = el(
        'article',
        {},
        el('h3', {}, r.model),
        el('p', {}, r.observation),
        el('p', {}, r.experiment),
        el('p', {}, r.check)
      );
      const linked = links[r.id] || [];
      for (const p of revisions.filter((p) => linked.includes(p.id)))
        entry.append(el('p', {}, 'Revision · ' + titleOf(p, ctx.pack)));
      const candidates = revisions.filter((p) => !linked.includes(p.id));
      if (candidates.length) {
        const select = el(
          'select',
          {},
          ...candidates.map((p) => el('option', { value: p.id }, titleOf(p, ctx.pack)))
        );
        entry.append(
          row(
            label('Later drawing of this criterion', select),
            button('Attach revision', async () => {
              try {
                await updateSetting('coachRevisions', {}, (old) => ({
                  ...old,
                  [r.id]: [...new Set([...(old[r.id] || []), select.value])],
                }));
                await renderKept();
              } catch (e) {
                status.textContent = e.message;
              }
            })
          )
        );
      }
      kept.append(entry);
    }
  }
  async function clear() {
    const active = pending?.id;
    await updateSetting(packetKey, {}, (prev) => {
      if (prev[pairKey]?.id !== active) return prev;
      const next = { ...prev };
      delete next[pairKey];
      return next;
    });
    response = null;
    pending = null;
    result.replaceChildren();
  }
  function renderResult() {
    result.replaceChildren();
    if (!response) return;
    if (response.kind !== 'feedback') {
      result.append(
        group(
          response.kind === 'clearer' ? 'Choose a clearer view' : 'Paper check',
          el('p', {}, response.message)
        )
      );
      return;
    }
    const r = response,
      advice = r.advice;
    result.append(
      group(
        'Local model suggestion',
        el('p', {}, r.model),
        el('h3', {}, 'Observation'),
        el('p', {}, advice.observation),
        el('h3', {}, 'Try this'),
        el('p', {}, advice.experiment),
        el('h3', {}, 'Look again'),
        el('p', {}, advice.check)
      )
    );
    if (page)
      result.append(
        action('Keep with drawing', async () => {
          try {
            if (earlier) {
              const note = {
                id: pending.id,
                earlier: earlier.id,
                later: page.id,
                skill: page.skill_id,
                criterion_key: [page.lesson_id, page.version, page.criterion_id].join('/'),
                reflection: pending.intent,
                comparison: [advice.observation, advice.experiment, advice.check].join(' '),
                model: r.model,
                model_artifacts: [r.weights_hash, r.projector_hash],
              };
              await updateSetting('revisionNotes', [], (old) =>
                old.filter((n) => n.id !== note.id).concat(note)
              );
            } else {
              const note = {
                id: pending.id,
                attempt: page.id,
                lesson: page.lesson_id,
                version: page.version,
                criterion: page.criterion_id,
                model: r.model,
                weights_hash: r.weights_hash,
                projector_hash: r.projector_hash,
                matching_reference: pending.reference,
                intent: pending.intent,
                ...advice,
              };
              await updateSetting('coachReviews', [], (old) =>
                old.filter((n) => n.id !== note.id).concat(note)
              );
            }
            await clear();
            await renderKept();
            status.textContent = 'Suggestion kept with the drawing.';
          } catch (e) {
            status.textContent = e.message;
          }
        })
      );
    result.append(
      button('Dismiss suggestion', async () => {
        try {
          await clear();
          status.textContent = 'Suggestion dismissed.';
        } catch (e) {
          status.textContent = e.message;
        }
      })
    );
  }
  localFile.addEventListener('change', async () => {
    try {
      const f = localFile.files[0];
      if (!f) return;
      if (f.size > 256 * 1024)
        throw new Error('Choose a compact JSON result from the local studio.');
      const packet = JSON.parse(await f.text());
      const current = (await getSetting(packetKey, {}))[pairKey],
        r = matchedResult(packet, current);
      await updateSetting(packetKey, {}, (prev) => {
        if (prev[pairKey]?.id !== current.id)
          throw new Error('A newer request exists. Choose its result.');
        return { ...prev, [pairKey]: { ...current, response: r } };
      });
      pending = current;
      response = r;
      renderResult();
      status.textContent = 'Local review opened.';
    } catch (e) {
      status.textContent = e.message;
    }
    localFile.value = '';
  });
  renderResult();
  await renderKept();
}
