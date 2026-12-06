import {
  el,
  button,
  action,
  row,
  group,
  label,
  mount,
  titleOf,
  asDataUrl,
  resourceUrl,
  download,
} from './workshop-dom.js';
import { getEdition, listPages, getPhoto, getSetting, updateSetting } from './library-store.js';

export const roles = ['Start', 'Entry', 'Confirmation', 'Missing field'];
const panelRoles = ['The walk', 'Living detail', 'Repeating edge', 'Find the page'];
const panelPrompts = [
  'Mark the start, one choice and the stop.',
  'Draw a feature someone could recognize at the stop.',
  'Carry a feature of the detail into the shared tile edge.',
  'Draw how a reader retrieves the field observation.',
];
const missing =
  'A required field is empty. Draw a short message beside that field and show where the reader can return to finish.';
const paperTest =
  'Give the reader a task. Ask where they would act first, then turn the corresponding card. Record their first choice in their own words. A solo shuffle can help rehearse the order.';
const views = new WeakMap();
const printStyles = `
*{box-sizing:border-box}body{margin:0 auto;max-width:270mm;padding:8mm;color:#151515;font:12pt/1.35 Georgia,serif;background:white}h1{font-size:22pt}h2{font-size:15pt;margin:0 0 4mm}p{margin:2mm 0}.label,small{font:9pt/1.35 Arial,sans-serif}.sheet{break-inside:avoid}.sheet img,.card img,.panel img{display:block;width:100%;height:100%;object-fit:contain;filter:grayscale(1)}figure{margin:0}.paper{display:grid;place-items:center;text-align:center;padding:4mm;border:1px dashed #777;height:100%;color:#444}.art{height:66mm}.edition .sheet{padding:5mm 0;border-top:1px solid #777}.edition .sheet:nth-of-type(2n){break-after:page}.strip{display:grid;grid-template-columns:repeat(4,minmax(0,1fr));height:108mm;border:1px solid #222}.panel{padding:4mm;overflow:hidden;border-right:1px dashed #555}.panel:last-child{border:0}.panel .art{height:46mm}.folds{display:grid;grid-template-columns:repeat(4,1fr);font:9pt Arial;margin-top:2mm}.grid{display:grid;grid-template-columns:repeat(2,minmax(0,1fr))}.card{height:100mm;padding:4mm;border:1px dashed #555;break-inside:avoid}.card .art{height:80mm}.key,.overflow{break-before:page}p,h2{overflow-wrap:anywhere}@media print{body{max-width:none;padding:0}h1{margin-top:0}@page{margin:12mm}}`;
function downloadPrint(doc, title, body) {
  const head = doc.head;
  head.append(
    el('meta', { charset: 'UTF-8' }),
    el('title', {}, title),
    el('style', {}, printStyles + (body.className === 'guide' ? '@page{size:landscape}' : ''))
  );
  doc.documentElement.lang = 'en';
  doc.body.className = body.className;
  doc.body.append(...body.childNodes);
  return '<!doctype html>\n' + doc.documentElement.outerHTML;
}
async function artwork(page, alt, fallback) {
  const blob = page?.media ? await getPhoto(page) : null;
  if (page?.media && !blob)
    throw new Error(
      'The stored photograph is unavailable. Restore the original or select another page.'
    );
  return el(
    'div',
    { class: 'art' },
    blob ? el('img', { src: await asDataUrl(blob), alt }) : el('div', { class: 'paper' }, fallback)
  );
}
function shorten(value) {
  const chars = Array.from(value);
  return chars.length <= 65 ? value : chars.slice(0, 64).join('') + '…';
}
export async function documentFor(kind, pages, pack) {
  const doc = document.implementation.createHTMLDocument(''),
    titles = {
      guide: 'An atlas of one square block',
      cards: 'Paper screen rehearsal',
      edition: 'Sketchbook edition',
    };
  const title = titles[kind];
  if (!title) throw new Error('Choose a publication format.');
  const body = el('main', { class: kind }, el('h1', {}, title));
  if (kind === 'edition') {
    if (!pages.length) throw new Error('Choose at least one drawing in Portfolio.');
    for (const [i, p] of pages.entries()) {
      const name = titleOf(p, pack);
      body.append(
        el(
          'article',
          { class: 'sheet' },
          el('small', {}, 'Sheet ' + (i + 1) + ' / ' + pages.length),
          el('h2', {}, name),
          await artwork(p, name, 'Attach your notebook drawing here.'),
          p.judgment?.observation ? el('p', {}, p.judgment.observation) : null
        )
      );
    }
  } else if (kind === 'guide') {
    if (pages.length > 4) throw new Error('Choose up to four drawings for this guide.');
    const strip = el('section', { class: 'strip' }),
      overflow = el('section', { class: 'overflow' }, el('h2', {}, 'Panel notes'));
    let extra = false;
    for (const [i, role] of panelRoles.entries()) {
      const p = pages[i],
        name = p ? titleOf(p, pack) : role;
      const desc = p?.caption || role,
        full = p ? name : 'Notebook page __________________';
      const hasLong = shorten(desc) !== desc || shorten(full) !== full;
      strip.append(
        el(
          'article',
          { class: 'panel' },
          el('small', {}, 'Guide page ' + (i + 1) + ' · ' + role),
          await artwork(p, name, p ? 'Draw here or attach your study.' : panelPrompts[i]),
          el('p', {}, shorten(desc)),
          el('p', { class: 'label' }, shorten(full) + (hasLong ? ' [notes]' : '')),
          i === 0
            ? el('p', { class: 'label' }, 'Place ___________   Edition / date ___________')
            : null
        )
      );
      if (hasLong) {
        extra = true;
        overflow.append(el('h2', {}, 'Panel ' + (i + 1) + ' · ' + role), el('p', {}, name));
        if (p?.caption && p.caption !== name) overflow.append(el('p', {}, p.caption));
      }
    }
    body.append(
      strip,
      el(
        'div',
        { class: 'folds' },
        ...['Cut outer border', '↑ Mountain', '↑ Valley', '↑ Mountain'].map((t) =>
          el('span', {}, t)
        )
      ),
      el('h2', {}, 'Fold the guide'),
      el(
        'p',
        {},
        'Print one-sided in landscape at 100%. Cut out the strip. With the drawings upright, fold panel 2 behind panel 1, reverse the middle crease, then fold the last crease away. Open the accordion left to right.'
      )
    );
    if (extra) body.append(overflow);
  } else {
    if (pages.length && (pages.length < 3 || pages.length > 4))
      throw new Error('A paper flow takes three or four drawings.');
    const grid = el('section', { class: 'grid' }),
      key = el('ol');
    for (let i = 0; i < 4; i++) {
      const p = pages[i];
      grid.append(
        el(
          'article',
          { class: 'card' },
          await artwork(p, 'Paper screen drawing', 'Draw or attach this screen here.')
        )
      );
      key.append(
        el(
          'li',
          {},
          el('strong', {}, roles[i]),
          el(
            'p',
            {},
            p ? titleOf(p, pack) : i === 3 ? missing : 'Draw this state on the matching card.'
          )
        )
      );
    }
    body.append(
      el('p', {}, 'Cut along the dashed lines. Give only the cards to the reader.'),
      grid,
      el('section', { class: 'key' }, el('h2', {}, 'Facilitator key'), el('p', {}, paperTest), key)
    );
  }
  return downloadPrint(doc, title, body);
}

export async function publication(ctx, kind) {
  if (!['edition', 'guide', 'cards'].includes(kind)) {
    mount(ctx, 'Publication unavailable', 'Choose a format from the Bench.');
    return;
  }
  const pages = await listPages(),
    byId = new Map(pages.map((p) => [p.id, p])),
    edition = await getEdition();
  let ids = edition.filter((id) => byId.has(id));
  const requested = ctx.query.get('flow');
  if (kind === 'cards' && ctx.query.has('blank')) ids = [];
  if (kind === 'cards' && requested) {
    const flows = await getSetting('flows', []),
      chosen = flows.find((f) => f[0] === requested);
    if (chosen) ids = chosen.filter((id) => byId.has(id));
  }
  let chosen = kind === 'edition' ? [...ids] : ids.slice(0, 4);
  if (ctx.signal.aborted) return;
  const host = mount(
    ctx,
    { guide: 'Foldable field guide', edition: 'Print edition', cards: 'Cut cards' }[kind],
    {
      guide:
        'Make an upright four-panel accordion. Choose the drawings in fold order, or print blank panels for the field.',
      edition: 'Print the ordered drawings from your portfolio, two to a sheet.',
      cards: 'Print four paper screens for a reader and a separate key for the facilitator.',
    }[kind]
  );
  const selections = el('section', { class: 'ws-panel' }),
    status = el('p', { role: 'status' }),
    preview = el('div', { class: 'ws-print-preview' });
  const frame = el('iframe', {
    title: 'Print document preview',
    sandbox: 'allow-same-origin allow-modals',
  });
  let output = null,
    revision = 0;
  const save = button('Download HTML', () => {
      if (output) download(new Blob([output], { type: 'text/html' }), kind + '.html');
    }),
    print = action('Print or save PDF', () => {
      if (output) frame.contentWindow.print();
    });
  frame.addEventListener('load', () => {
    if (output) {
      print.disabled = false;
    }
  });
  async function render() {
    const job = ++revision;
    output = null;
    save.disabled = true;
    print.disabled = true;
    selections.replaceChildren();
    preview.replaceChildren();
    status.textContent = '';
    const list = el('ol', { class: 'ws-selection' });
    for (const [i, id] of chosen.entries()) {
      const p = byId.get(id),
        name = titleOf(p, ctx.pack),
        li = el('li', {}, el('span', {}, name));
      if (kind === 'guide') {
        const earlier = button(
          'Earlier',
          () => {
            [chosen[i - 1], chosen[i]] = [chosen[i], chosen[i - 1]];
            render();
          },
          { disabled: i === 0, 'aria-label': 'Move ' + name + ' earlier' }
        );
        const later = button(
          'Later',
          () => {
            [chosen[i], chosen[i + 1]] = [chosen[i + 1], chosen[i]];
            render();
          },
          { disabled: i === chosen.length - 1, 'aria-label': 'Move ' + name + ' later' }
        );
        li.append(
          row(
            earlier,
            later,
            button(
              'Remove',
              () => {
                chosen.splice(i, 1);
                render();
              },
              { 'aria-label': 'Remove ' + name }
            )
          )
        );
      }
      list.append(li);
    }
    selections.append(el('h2', {}, kind === 'guide' ? 'Panel order' : 'Drawing order'), list);
    if (kind === 'guide') {
      const available = ids.filter((id) => !chosen.includes(id));
      if (available.length && chosen.length < 4) {
        const select = el(
          'select',
          {},
          ...available.map((id) => el('option', { value: id }, titleOf(byId.get(id), ctx.pack)))
        );
        selections.append(
          row(
            label('Add an edition drawing', select),
            button('Add panel', () => {
              chosen.push(select.value);
              render();
            })
          )
        );
      }
      if (chosen.length)
        selections.append(
          button('Use blank template', () => {
            chosen = [];
            render();
          })
        );
    }
    selections.append(
      button('Arrange drawings in Portfolio', () => ctx.go('/sketchbook/portfolio'))
    );
    try {
      const html = await documentFor(
        kind,
        chosen.map((id) => byId.get(id)),
        ctx.pack
      );
      if (job !== revision || ctx.signal.aborted) return;
      output = html;
      preview.append(frame);
      frame.srcdoc = html;
      save.disabled = false;
    } catch (e) {
      if (job === revision) status.textContent = e.message;
    }
  }
  host.append(selections, row(print, save), status, preview);
  await render();
}

export async function screens(ctx) {
  const pages = await listPages(),
    byId = new Map(pages.map((p) => [p.id, p])),
    edition = (await getEdition()).filter((id) => byId.has(id));
  let flows = (await getSetting('flows', [])).filter(
    (ids) => ids.length >= 3 && ids.every((id) => byId.has(id))
  );
  if (ctx.signal.aborted) return;
  // Keep the active trial while the facilitator visits Portfolio in this tab.
  const state = views.get(ctx.root) || { ids: [], card: 0, task: '', note: '', reader: false };
  views.set(ctx.root, state);
  if (state.ids.some((id) => !byId.has(id)))
    Object.assign(state, { ids: [], card: 0, reader: false });
  if (!state.ids.length && flows.length) state.ids = flows[0].slice();
  const host = mount(
    ctx,
    'Paper screens',
    'Test one task with a stack of drawings from the edition.'
  );
  const body = el('div', { class: 'ws-flow' });
  host.append(body);
  const keys = new Map();
  let drawCount = 0;
  async function art(p, reader) {
    if (!p?.media)
      return el(
        'div',
        { class: 'ws-paper' },
        reader
          ? 'Use the paper drawing your facilitator shows you.'
          : p
            ? 'Use the notebook drawing for this card.'
            : missing
      );
    let src = keys.get(p.id);
    if (!src) {
      const blob = await getPhoto(p);
      if (!blob) return el('p', {}, 'Photograph unavailable. Use the original paper drawing.');
      src = resourceUrl(blob, ctx.signal);
      keys.set(p.id, src);
    }
    return el('img', {
      class: 'ws-card-photo',
      alt: reader ? 'Paper screen drawing' : titleOf(p, ctx.pack),
      src,
    });
  }
  function changeCard(i) {
    state.card = i;
    render();
  }
  async function render() {
    const id = ++drawCount,
      error = el('p', { role: 'status' }),
      p = byId.get(state.ids[state.card]),
      images = state.ids.length ? await art(p, state.reader) : null;
    if (id !== drawCount || ctx.signal.aborted) return;
    body.replaceChildren();
    host.querySelector('header').hidden = state.reader;
    const selected = state.ids;
    if (state.reader && selected.length) {
      body.append(
        group(
          'Reader view',
          el('p', {}, state.task.trim() || 'Point to what you would do next.'),
          images,
          button('Facilitator controls', () => {
            state.reader = false;
            render();
          })
        )
      );
      return;
    }
    const setup = group(
      'Edition',
      el(
        'p',
        {},
        edition.length < 3
          ? 'Choose ' +
              (3 - edition.length) +
              ' more drawing' +
              (edition.length === 2 ? '' : 's') +
              ' to prepare Start, Entry and Confirmation. An optional fourth card holds a missing field.'
          : 'The first three drawings are Start, Entry and Confirmation. A fourth can show a missing field.'
      )
    );
    const items = el('ol');
    edition
      .slice(0, 4)
      .forEach((id, i) =>
        items.append(el('li', {}, roles[i] + ' · ' + titleOf(byId.get(id), ctx.pack)))
      );
    setup.append(items);
    setup.append(
      row(
        button(
          edition.length < 3 ? 'Choose drawings in Portfolio' : 'Arrange drawings in Portfolio',
          () => ctx.go('/sketchbook/portfolio')
        ),
        button('Print blank cut cards', () => ctx.go('/bench/print/cards?blank=1'))
      )
    );
    if (edition.length >= 3)
      setup.append(
        action('Save edition as a flow', async (e) => {
          e.currentTarget.disabled = true;
          try {
            const ids = edition.slice(0, 4);
            await updateSetting('flows', [], (prev) =>
              prev.filter((f) => f[0] !== ids[0]).concat([ids])
            );
            flows = await getSetting('flows', []);
            Object.assign(state, { ids, card: 0, note: '', reader: false });
            await render();
          } catch (err) {
            error.textContent = err.message;
            e.target.disabled = false;
          }
        })
      );
    body.append(setup, error);
    if (flows.length) {
      const chooser = el(
        'select',
        {},
        ...flows.map((f) => el('option', { value: f[0] }, titleOf(byId.get(f[0]), ctx.pack)))
      );
      chooser.value = selected[0] || '';
      chooser.addEventListener('change', () => {
        Object.assign(state, {
          ids: [...flows.find((f) => f[0] === chooser.value)],
          card: 0,
          note: '',
          reader: false,
        });
        render();
      });
      body.append(label('Saved flows', chooser));
    }
    if (!selected.length) return;
    const task = el('input', {
      type: 'text',
      value: state.task,
      placeholder: 'What should the reader try to do?',
      oninput: (e) => {
        state.task = e.target.value;
      },
    });
    const notes = await getSetting('readerNotes', {});
    if (id !== drawCount || ctx.signal.aborted) return;
    const turns = [
      [['Begin entry', 1]],
      [
        ['Submit completed field', 2],
        ['Submit empty field', 3],
      ],
      [['Restart test', 0]],
      [['Correct the field', 1]],
    ][state.card];
    const editor = el('textarea', {
      rows: 2,
      placeholder: 'Which action did the reader try?',
      oninput: (e) => {
        state.note = e.target.value;
      },
    });
    editor.value = state.note;
    body.append(
      group(
        'Reader trial',
        el('p', {}, paperTest),
        label('Reader’s task', task),
        action('Show card to reader', () => {
          state.reader = true;
          render();
        }),
        el('h3', {}, 'Card ' + (state.card + 1) + ' · ' + roles[state.card]),
        images,
        row(...turns.map(([title, n]) => button(title, () => changeCard(n))))
      ),
      group(
        'Reader notes for the start study',
        ...(notes[selected[0]] || []).map((text) => el('blockquote', {}, text)),
        label('First attempt', editor),
        row(
          button('Keep reader note', async () => {
            const value = state.note.trim();
            if (!value) {
              error.textContent = 'Enter the reader’s first action.';
              return;
            }
            try {
              await updateSetting('readerNotes', {}, (prev) => ({
                ...prev,
                [selected[0]]: [...new Set([...(prev[selected[0]] || []), value])],
              }));
              state.note = '';
              await render();
            } catch (err) {
              error.textContent = err.message;
            }
          }),
          button('Export cut cards', () =>
            ctx.go('/bench/print/cards?flow=' + encodeURIComponent(selected[0]))
          )
        )
      )
    );
  }
  await render();
}
