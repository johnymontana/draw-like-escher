import {
  contours,
  hillY,
  tileExample,
  dist,
  clamp,
  measure,
  snap,
  tileCopy,
  tileSeams,
  crossings,
  slopeSummary,
} from './workshop-geometry.js';
import {
  el,
  button,
  action,
  row,
  group,
  mount,
  graphic,
  line,
  dot,
  editSurface,
  resourceUrl,
  studyContext,
} from './workshop-dom.js';
import { getPage, getPhoto, getSetting, updateSetting } from './library-store.js';

const pts = (points) => points.map((p) => p.join(',')).join(' ');
const textSvg = (pos, text) => {
  const node = graphic('text', { x: pos[0], y: pos[1], class: 'ws-svg-label' });
  node.textContent = text;
  return node;
};
function crosshair(p, size) {
  const g = graphic('g', { class: 'ws-crosshair' });
  g.append(
    line([p[0] - size, p[1]], [p[0] + size, p[1]]),
    line([p[0], p[1] - size], [p[0], p[1] + size])
  );
  return g;
}
function toolControl(text, fn, draw) {
  return button(text, () => {
    fn();
    draw();
  });
}

export function seamDiagnosis(points, rotate) {
  if (new Set(points.map((p)=>p.join(','))).size < 3) return 'Mark at least three distinct corners.';
  const seams = tileSeams(points, rotate);
  if (!seams) return 'The outline crosses or retraces itself. Undo the crossing and follow the perimeter once.';
  return seams.length ? seams.length + ' unmatched edge segments. Follow the accented edges.' : 'Every edge of the center tile meets its neighbor.';
}

// Preserve the order of fast pen and keyboard edits across asynchronous storage commits.
let tileWrites = Promise.resolve();
function saveTile(change) {
  const write = tileWrites.then(() => updateSetting('tileStudies', {}, change));
  tileWrites = write.catch(() => {});
  return write;
}

export async function tile(ctx) {
  await tileWrites;
  const saved = await getSetting('tileStudies', {});
  if (ctx.signal.aborted) return;
  const host = mount(
    ctx,
    'Tile preview',
    'Trace a boundary on the shaded square. Test whether a neighbor receives the same edge.'
  );
  let points = structuredClone(saved.draft?.points || tileExample),
    cursor = [0, 0],
    rotate = saved.draft?.rotate || false,
    zoom = false;
  const kept = el('div');
  let previous = JSON.stringify({points,rotate});
  function rememberDraft() {
    const draft = {points:structuredClone(points),rotate}, fingerprint=JSON.stringify(draft);
    if (previous === fingerprint) return;
    previous = fingerprint;
    saveTile((old) => ({...old,draft})).catch((error) => {
      previous = null;
      ctx.notify(error.message);
    });
  }
  function showAlternatives(items) {
    kept.replaceChildren(...items.map((entry, i) => button(
      'Open construction ' + (i+1) + ' · ' + (entry.rotate ? 'Quarter-turn' : 'Slide') + ' · ' + seamDiagnosis(entry.points, entry.rotate),
      () => {points = structuredClone(entry.points); rotate = entry.rotate; draw();}
    )));
  }
  const status = el('p', { role: 'status' }),
    outline = el('p'),
    repeat = graphic('svg', {
      viewBox: '-9 -9 34 34',
      role: 'img',
      'aria-label': 'Nine copies of your tile',
      class: 'ws-surface ws-tile',
    });
  const grid = editSurface(
    '-2.8 -2.8 13.6 13.6',
    'Outline grid',
    () => cursor,
    (p) => {
      const mark = p.map((n) => clamp(Math.round(n), -2, 10));
      if (!points.length || dist(points.at(-1), mark) > 0) points.push(mark);
      cursor = mark;
    },
    (step, n) => {
      cursor = cursor.map((v, i) => clamp(v + step[i] * n, -2, 10));
    },
    draw
  );
  grid.classList.add('ws-tile');
  const slide = button('Slide', () => {
      rotate = false;
      draw();
    }),
    turn = button('Quarter-turn', () => {
      rotate = true;
      draw();
    }),
    scale = button('Enlarge repeat', () => {
      zoom = !zoom;
      draw();
    });
  function draw() {
    grid.replaceChildren(graphic('rect', { x: 0, y: 0, width: 8, height: 8, class: 'ws-square' }));
    for (let i = -2; i <= 10; i++)
      grid.append(
        line([i, -2], [i, 10], { class: 'ws-grid' }),
        line([-2, i], [10, i], { class: 'ws-grid' })
      );
    grid.append(graphic('polyline', { points: pts(points), class: 'ws-boundary' }));
    for (const p of points) grid.append(dot(p, 0.15, { class: 'ws-mark' }));
    grid.append(crosshair(cursor, 0.35));
    repeat.replaceChildren();
    repeat.setAttribute('viewBox', zoom ? '-2 -2 12 12' : '-10 -10 36 36');
    for (let y = -1; y <= 1; y++)
      for (let x = -1; x <= 1; x++) {
        repeat.append(
          graphic('polygon', {
            points: pts(tileCopy(points, x, y, rotate)),
            class: x === 0 && y === 0 ? 'ws-center-tile' : 'ws-neighbor',
          })
        );
      }
    const seams = tileSeams(points, rotate);
    if (seams) for (const [a, b] of seams) repeat.append(line(a, b, { class: 'ws-seam' }));
    const message = seamDiagnosis(points, rotate);
    rememberDraft();
    status.textContent = message;
    outline.textContent =
      'Grid cursor ' +
      cursor.join(', ') +
      '. Boundary in order: ' +
      (points.length ? pts(points) : 'empty') +
      '.';
    repeat.setAttribute('aria-label', (rotate ? 'Rotated' : 'Translated') + ' copies. ' + message);
    slide.setAttribute('aria-pressed', String(!rotate));
    turn.setAttribute('aria-pressed', String(rotate));
    scale.textContent = zoom ? 'Show whole repeat' : 'Enlarge repeat';
  }
  host.append(
    el(
      'div',
      { class: 'ws-pair' },
      group(
        'Boundary',
        grid,
        outline,
        row(
          toolControl(
            'New outline',
            () => {
              points = [];
              cursor = [0, 0];
            },
            draw
          ),
          toolControl('Undo point', () => points.pop(), draw),
          toolControl(
            'Example tile',
            () => {
              points = tileExample.map((p) => [...p]);
            },
            draw
          )
        )
      ),
      group('Repeat', repeat, row(slide, turn, scale), status,
        button('Keep this construction', async () => {
          if (!points.length) return ctx.notify('Mark an outline first.');
          const entry = {id:crypto.randomUUID(), points:structuredClone(points), rotate};
          await saveTile((old) => ({
            ...old, alternatives:[...(old.alternatives || []),entry],
          }));
          if (!ctx.signal.aborted) showAlternatives((await getSetting('tileStudies', {})).alternatives || []);
        }), kept)
    )
  );
  showAlternatives(saved.alternatives || []);
  draw();
}

export async function terrain(ctx) {
  const initial = await getSetting('terrainProfiles', []);
  if (ctx.signal.aborted) return;
  const host = mount(
    ctx,
    'Terrain profile',
    'Read the contour lines as heights on a sheet of paper. Place pencil ticks where your transect crosses them.'
  );
  let start = [90, hillY],
    end = [690, hillY],
    cursor = [390, hillY],
    marks = [],
    checked = false, revealed = false,
    points = crossings(start, end),
    records = initial,
    message = 'Mark the crossings of the west-to-east line.';
  const status = el('p', { role: 'status' }),
    coord = el('p'),
    result = el('section'),
    history = el('div'),
    plot = graphic('svg', {
      viewBox: '0 0 500 160',
      role: 'img',
      class: 'ws-profile',
      'aria-label': 'Elevation profile',
    });
  const grid = editSurface(
    '30 45 720 350',
    'Contour plan',
    () => cursor,
    place,
    (s, n) => {
      cursor = [clamp(cursor[0] + s[0] * n * 5, 30, 750), clamp(cursor[1] + s[1] * n * 5, 65, 372)];
    },
    draw
  );
  function place(p) {
    cursor = [clamp(p[0], 30, 750), clamp(p[1], 65, 372)];
    if (!start) {
      start = cursor;
      message = 'Mark the end of your path.';
      return;
    }
    if (!end) {
      if (dist(start, cursor) < 5) {
        message = 'Choose an end farther from the start.';
        return;
      }
      end = cursor;
      points = crossings(start, end);
      message = points.length
        ? 'Tick a contour where it meets the line.'
        : 'This path misses the hill.';
      return;
    }
    let hit = -1,
      nearest = 12;
    points.forEach((v, i) => {
      const d = dist(v.site, cursor);
      if (d <= nearest) {
        nearest = d;
        hit = i;
      }
    });
    if (hit < 0) {
      message = 'Place a tick where a contour meets the path.';
      return;
    }
    const along = clamp(((cursor[0]-start[0])*(end[0]-start[0]) + (cursor[1]-start[1])*(end[1]-start[1])) / dist(start,end)**2, 0, 1);
    marks = marks.some((m) => m.index===hit) ? marks.filter((m) => m.index!==hit) :
      [...marks, {index:hit, t:along, site:[...cursor], kind:points[hit].kind, h:points[hit].h}];
    checked = false;
    message = marks.length + ' survey marks placed.';
  }
  function reset(example) {
    start = example ? [90, hillY] : null;
    end = example ? [690, hillY] : null;
    marks = [];
    revealed = false;
    points = example ? crossings(start, end) : [];
    checked = false;
    message = example ? 'Mark the west-to-east crossings.' : 'Mark the start of a path.';
    draw();
  }
  function survey(points) {
    return points.map((p) => (p.kind === 'spot' ? 'spot height ' : 'contour ') + p.h + ' m at ' + Math.round(p.t * 100) + '%').join(', ');
  }
  function report(r) {
    const path = 'From (' + r.start.join(', ') + ') to (' + r.end.join(', ') + '). ';
    if (!Array.isArray(r.marks)) return path + 'Historic transect. Only the endpoints were recorded.';
    const model = crossings(r.start,r.end);
    const count = r.marks.length;
    const summary = count === 0 ? (r.revealed ? 'Model study. No learner marks.' : 'Unmarked path.') :
      (count === model.length ? 'Complete survey' : 'Partial survey') + ' · ' + count + ' learner marks. ' + survey(r.marks);
    return path + summary + (r.revealed ? ' Model revealed. ' + survey(model) : ' Model kept covered.');
  }
  function draw() {
    grid.replaceChildren();
    for (const [cx, rx, ry, h] of contours) {
      grid.append(
        graphic('ellipse', { cx, cy: hillY, rx, ry, class: 'ws-contour' }),
        textSvg([cx - rx + 2, hillY - 3], String(h))
      );
    }
    grid.append(crosshair([515, hillY], 4));
    if (start) grid.append(dot(start, 5, { class: 'ws-point' }));
    if (end) {
      grid.append(
        line(start, end, { class: 'ws-transect' }),
        graphic('rect', { x: end[0] - 4, y: end[1] - 4, width: 8, height: 8, class: 'ws-point' })
      );
    }
    if (checked) {
      for (const p of points) grid.append(crosshair(p.site, 5));
    }
    for (const mark of marks) grid.append(dot(mark.site, 4, { class: 'ws-point' }));
    grid.append(crosshair(cursor, 8));
    coord.textContent =
      'Cursor ' +
      Math.round((cursor[0] - 30) / 7.2) +
      '% east and ' +
      Math.round((cursor[1] - 65) / 3.07) +
      '% south of the upper-left corner.';
    plot.replaceChildren(
      line([22, 10], [22, 140], { class: 'ws-axis' }),
      line([22, 140], [488, 140], { class: 'ws-axis' })
    );
    for (const h of [100, 120, 140]) plot.append(textSvg([0, 143 - (h - 100) * 2.5], String(h)));
    const visible = checked ? points : [...marks].sort((a,b) => a.t-b.t);
    const heights = visible.map((p) => [22 + p.t * 457, 140 - (p.h - 100) * 2.5]);
    if (heights.length) {
      plot.append(graphic('polyline', { points: pts(heights), class: 'ws-transect' }));
      heights.forEach((p) => plot.append(dot(p, 3, { class: 'ws-point' })));
    }
    plot.setAttribute(
      'aria-label',
      visible.length
        ? (checked ? 'Model profile. ' : 'Your placed marks. ') + survey(visible)
        : 'Elevation profile awaiting survey marks.'
    );
    result.textContent = checked
      ? survey(points) + '. ' + slopeSummary(points)
      : 'Horizontal distance follows your marked path. Heights range from 100 to 145 m.';
    status.textContent = message;
    history.replaceChildren(
      ...records.map((record, i) => el('p', {}, 'Path ' + (i + 1) + ' · ' + report(record)))
    );
  }
  const check = button('Check crossings', () => {
    if (points.length) {
      checked = revealed = true;
      const count = (items, kind) => items.filter((p) => p.kind===kind).length;
      message = count(marks,'contour')+' of '+count(points,'contour')+' contour crossings and '+count(marks,'spot')+' of '+count(points,'spot')+' spot heights marked. Model revealed.';
    } else message = 'Choose a transect that crosses the hill.';
    draw();
  });
  const keep = button('Record path', async () => {
    if (!start || !end) {
      message = 'Choose both endpoints before recording.';
      draw();
      return;
    }
    const record = { id:crypto.randomUUID(), start:[...start], end:[...end],
      marks:marks.map(({index,...mark})=>mark), revealed };
    try {
      await updateSetting('terrainProfiles', [], (prev) => [...prev,record]);
      records = await getSetting('terrainProfiles', []);
      message = 'Path recorded.';
    } catch (e) {
      message = e.message;
    }
    draw();
  });
  const copy = button('Copy recorded profiles', async () => {
    try {
      await navigator.clipboard.writeText(
        records.map((r, i) => 'Path ' + (i + 1) + '. ' + report(r)).join('\n')
      );
      message = 'Profiles copied.';
    } catch {
      message = 'Select the recorded text to copy it.';
    }
    draw();
  });
  host.append(
    row(
      button('West to east', () => reset(true)),
      button('New path', () => reset(false)),
      toolControl(
        'Undo mark',
        () => {
          if (marks.length) marks.pop();
          else if (end) {
            end = null;
            points = [];
          } else start = null;
          checked = false;
          message = 'Last mark removed.';
        },
        draw
      ),
      check,
      keep
    ),
    el(
      'div',
      { class: 'ws-pair' },
      group('Contour plan', grid, coord),
      group('Elevation profile', plot, result)
    ),
    status,
    group('Recorded paths', history, copy)
  );
  draw();
}

export async function guides(ctx) {
  const pageId = ctx.query.get('page'),
    page = pageId ? await getPage(pageId) : null;
  if (ctx.signal.aborted) return;
  if (pageId && !page) {
    mount(ctx, 'Drawing unavailable', 'Open the original sheet in this sketchbook.');
    return;
  }
  const { lesson, step, current } = studyContext(ctx.pack, ctx.query, page);
  const asset = lesson?.assets.find((a) => a.id === step?.asset);
  const reference =
    current && (lesson.assets.find((a) => a.id === 'study') || asset || lesson.assets[0]);
  const reflect = !page && ctx.settings.leftHanded && asset?.left_hand_description;
  const blob = page && (await getPhoto(page));
  if (ctx.signal.aborted) return;
  let imageUrl = blob
    ? resourceUrl(blob, ctx.signal)
    : !page && !ctx.query.has('hidden') && asset && /\.(png|jpe?g|webp)$/i.test(asset.path)
      ? lesson.base + asset.path
      : null;
  const host = mount(
    ctx,
    'Measure a proportion',
    'Choose two edges that meet at A. Compare the lengths on your page before you reveal the measurement.'
  );
  const status = el('p', { role: 'status' }),
    prompt = el('p'),
    answer = el('p'),
    panel = el('section', { class: 'ws-panel' });
  let prediction = '',
    marks = [],
    shown = false,
    unaided = false,
    zoom = false,
    fine = false,
    snapping = false;
  let w = 600,
    h = 400,
    cursor = [300, 200],
    message = '';
  if (imageUrl) {
    const test = new Image();
    test.src = imageUrl;
    try {
      await test.decode();
      w = test.naturalWidth;
      h = test.naturalHeight;
      cursor = [w / 2, h / 2];
    } catch {
      imageUrl = null;
      message = 'This image could not be read. Use the paper check.';
    }
    if (ctx.signal.aborted) return;
  }
  const grid = editSurface(
    '0 0 ' + w + ' ' + h,
    'Landmark image',
    () => cursor,
    (p) => {
      if (shown || unaided || marks.length >= 3) return;
      const bounded = p.map((v, i) => clamp(v, 0, i ? h : w));
      const point = snapping ? snap(bounded, marks, Math.max(1, Math.min(w, h) * 0.006)) : bounded;
      if (marks.every((v) => dist(v, point) >= 0.5)) {
        marks.push(point);
        cursor = point;
      }
    },
    (step, n) => {
      const size = fine ? 1 : Math.max(1, Math.min(w, h) / 50);
      cursor = cursor.map((v, i) => clamp(v + step[i] * n * size, 0, i ? h : w));
    },
    draw
  );
  const predict = el(
    'select',
    {
      onchange: (e) => {
        prediction = e.target.value;
        draw();
      },
    },
    el('option', { value: '' }, 'Choose a prediction'),
    ...['AC is shorter', 'About equal', 'AC is longer'].map((x) => el('option', { value: x }, x))
  );
  const zoomBtn = button('Enlarge', () => {
      zoom = !zoom;
      draw();
    }),
    fineBtn = button('Fine movement', () => {
      fine = !fine;
      draw();
    }),
    snapBtn = button('Align to axes', () => {
      snapping = !snapping;
      draw();
    });
  const reveal = action('Reveal measurements', () => {
    if (!prediction) message = 'Choose a prediction first.';
    else if (imageUrl && !measure(marks)) message = 'Place three distinct landmarks first.';
    else {
      shown = true;
      message = 'Compare the measured result with your prediction.';
    }
    draw();
  });
  const repeat = button('Repeat unaided', () => {
    unaided = true;
    shown = false;
    zoom = false;
    message = 'Repeat the check on fresh paper.';
    draw();
  });
  const reset = button('Reset marks', () => {
    marks = [];
    prediction = '';
    predict.value = '';
    shown = false;
    unaided = false;
    zoom = false;
    message = '';
    draw();
  });
  const edit = row(
    zoomBtn,
    fineBtn,
    snapBtn,
    toolControl(
      'Undo mark',
      () => {
        marks.pop();
      },
      draw
    )
  );
  function draw() {
    grid.replaceChildren();
    const anchor = marks.length
      ? marks.reduce((p, s) => [p[0] + s[0] / marks.length, p[1] + s[1] / marks.length], [0, 0])
      : cursor;
    grid.setAttribute(
      'viewBox',
      zoom
        ? [
            clamp(anchor[0] - w / 4, 0, w / 2),
            clamp(anchor[1] - h / 4, 0, h / 2),
            w / 2,
            h / 2,
          ].join(' ')
        : [0, 0, w, h].join(' ')
    );
    if (imageUrl) {
      const picture = graphic('image', { href: imageUrl, width: w, height: h });
      if (reflect) picture.setAttribute('transform', 'translate(' + w + ' 0) scale(-1 1)');
      grid.append(picture);
    }
    const k = Math.min(w, h) / 70;
    if (!unaided) {
      if (marks.length > 1) grid.append(line(marks[0], marks[1], { class: 'ws-measure' }));
      if (marks.length === 3) grid.append(line(marks[0], marks[2], { class: 'ws-measure' }));
      marks.forEach((p, i) => {
        grid.append(dot(p, k * 0.4, { class: 'ws-point' }));
        const t = textSvg([p[0] + k, p[1] - k], ['A', 'B', 'C'][i]);
        t.style.fontSize = k * 2.3 + 'px';
        grid.append(t);
      });
      if (shown && marks.length)
        grid.append(line([marks[0][0], 0], [marks[0][0], h], { class: 'ws-plumb' }));
      if (!shown) grid.append(crosshair(cursor, k));
    }
    grid.style.display = imageUrl ? '' : 'none';
    edit.hidden = !imageUrl || shown || unaided;
    predict.disabled = shown || unaided;
    reveal.hidden = shown || unaided;
    repeat.hidden = !shown;
    for (const [btn, v] of [
      [zoomBtn, zoom],
      [fineBtn, fine],
      [snapBtn, snapping],
    ])
      btn.setAttribute('aria-pressed', String(v));
    prompt.textContent = unaided
      ? 'Cover the measurements and repeat from memory.'
      : !imageUrl
        ? 'On your drawing, choose corner A and mark B and C on its two edges.'
        : marks.length < 3
          ? 'Place ' +
            ['A at the shared corner.', 'B on the first edge.', 'C on the second edge.'][
              marks.length
            ]
          : 'A, B and C placed. Predict how AC compares with AB.';
    const m = measure(marks);
    answer.textContent = shown
      ? m
        ? 'AC is ' +
          m.ratio.toFixed(2) +
          ' × AB. Angle BAC is ' +
          m.angle.toFixed(1) +
          '°. B is ' +
          Math.abs(m.plumb).toFixed(2) +
          ' × AB ' +
          (m.plumb < 0 ? 'left' : 'right') +
          ' of the vertical through A.'
        : 'Hold a pencil upright at A. Transfer AB to a paper strip, compare AC in units of AB, then trace the two rays onto a scrap to compare their angle.'
      : '';
    status.textContent = message;
    if (imageUrl)
      grid.setAttribute(
        'aria-label',
        'Landmark image. Cursor at ' +
          Math.round((cursor[0] / w) * 100) +
          '% across, ' +
          Math.round((cursor[1] / h) * 100) +
          '% down. ' +
          marks.length +
          ' landmarks placed. Arrow keys move. Space marks.'
      );
  }
  if (reference) {
    const photo = el('img', {
      src: lesson.base + reference.path,
      alt: reference.description,
      class: 'ws-review-photo',
    });
    host.append(
      el(
        'details',
        { class: 'ws-panel' },
        el('summary', {}, 'Lesson reference'),
        photo,
        el('p', {}, reference.description)
      )
    );
  }
  if (!page && asset && imageUrl) panel.append(el('p', {}, reflect || asset.description));
  panel.append(
    prompt,
    grid,
    edit,
    el('label', { class: 'ws-field' }, 'Your prediction', predict),
    row(reveal, repeat, reset),
    answer,
    status
  );
  host.append(panel);
  draw();
}
