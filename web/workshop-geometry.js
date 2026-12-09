// Coordinates, contour survey and sample boundary follow the desktop paper exercises.
export const contours = [
  [390, 280, 124, 100],
  [430, 200, 93, 110],
  [470, 120, 65, 120],
  [500, 60, 39, 130],
  [515, 20, 15, 140],
];
export const hillY = 218;
export const tileExample = [
  [0, 0],
  [8, 0],
  [8, 2],
  [10, 4],
  [8, 6],
  [8, 8],
  [0, 8],
  [0, 6],
  [2, 4],
  [0, 2],
];
export const dist = (a, b) => Math.hypot(a[0] - b[0], a[1] - b[1]);
export const clamp = (v, min, max) => Math.max(min, Math.min(max, v));

export function measure([a, b, c]) {
  if (!a || !b || !c) return null;
  const ab = dist(a, b),
    ac = dist(a, c);
  if (Math.min(ab, ac, dist(b, c)) < 0.5) return null;
  const dot = (b[0] - a[0]) * (c[0] - a[0]) + (b[1] - a[1]) * (c[1] - a[1]);
  return {
    ratio: ac / ab,
    angle: (Math.acos(clamp(dot / (ab * ac), -1, 1)) * 180) / Math.PI,
    plumb: (b[0] - a[0]) / ab,
  };
}

export function snap(point, marks, tolerance) {
  return point.map((value, i) => {
    const axis = marks.map((p) => p[i]).filter((v) => Math.abs(v - value) <= tolerance);
    return axis.sort((x, y) => Math.abs(x - value) - Math.abs(y - value))[0] ?? value;
  });
}

export function tileCopy(boundary, col, row, rotate) {
  const turns = rotate ? (((col + row) % 4) + 4) % 4 : 0;
  return boundary.map(([x, y]) => {
    for (let n = 0; n < turns; n++) [x, y] = [8 - y, x];
    return [x + 8 * col, y + 8 * row];
  });
}

function edges(points) {
  const result = [];
  for (let i = 0; i < points.length; i++) {
    const a = points[i],
      b = points[(i + 1) % points.length],
      x = b[0] - a[0],
      y = b[1] - a[1];
    let n = Math.abs(x),
      m = Math.abs(y);
    while (m) [n, m] = [m, n % m];
    for (let j = 0; j < n; j++)
      result.push([
        [a[0] + (x * j) / n, a[1] + (y * j) / n],
        [a[0] + (x * (j + 1)) / n, a[1] + (y * (j + 1)) / n],
      ]);
  }
  return result;
}

const turn = (a, b, c) => (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
const on = (a, b, p) =>
  turn(a, b, p) === 0 && p.every((v, i) => v >= Math.min(a[i], b[i]) && v <= Math.max(a[i], b[i]));
function crosses(a, b, c, d) {
  return (
    (turn(a, b, c) * turn(a, b, d) < 0 && turn(c, d, a) * turn(c, d, b) < 0) ||
    on(a, b, c) ||
    on(a, b, d) ||
    on(c, d, a) ||
    on(c, d, b)
  );
}

export function tileSeams(points, rotate = false) {
  if (points.length > 1 && dist(points[0], points.at(-1)) === 0) points = points.slice(0, -1);
  const n = points.length;
  if (n < 3) return null;
  for (let i = 0; i < n; i++) {
    const a = points[i],
      b = points[(i + 1) % n],
      c = points[(i + 2) % n];
    if (dist(a, b) === 0 || on(a, b, c) || on(b, c, a)) return null;
    for (let j = i + 2; j < n; j++) {
      if ((j + 1) % n !== i && crosses(a, b, points[j], points[(j + 1) % n])) return null;
    }
  }
  const neighbors = new Set();
  for (let r = -1; r <= 1; r++)
    for (let c = -1; c <= 1; c++) {
      if (!r && !c) continue;
      for (const [a, b] of edges(tileCopy(points, c, r, rotate))) neighbors.add([b, a].join('|'));
    }
  return edges(points).filter((edge) => !neighbors.has(edge.join('|')));
}

export function crossings(start, end) {
  const dx = end[0] - start[0],
    dy = end[1] - start[1],
    len = dist(start, end),
    points = [];
  if (len < 1) return points;
  const append = (t, h, kind = 'contour') => points.push({ t, h, kind, site: [start[0] + dx * t, start[1] + dy * t] });
  for (const [cx, rx, ry, h] of contours) {
    const x = (start[0] - cx) / rx,
      y = (start[1] - hillY) / ry,
      u = dx / rx,
      v = dy / ry;
    const a = u * u + v * v,
      b = x * u + y * v,
      d = b * b - a * (x * x + y * y - 1);
    if (d < -1e-10) continue;
    const spread = Math.sqrt(Math.max(0, d));
    const roots = spread < 1e-7 ? [-b / a] : [(-b - spread) / a, (-b + spread) / a];
    roots.filter((t) => t >= -1e-9 && t <= 1 + 1e-9).forEach((t) => append(clamp(t, 0, 1), h));
  }
  const summit = [515, hillY],
    t = ((summit[0] - start[0]) * dx + (summit[1] - start[1]) * dy) / (len * len);
  if (t >= 0 && t <= 1 && dist(summit, [start[0] + t * dx, start[1] + t * dy]) < 1e-6)
    append(t, 145, 'spot');
  return points.sort((a, b) => a.t - b.t);
}

export function slopeSummary(points) {
  const pairs = contours
    .map((c) => points.filter((p) => p.h === c[3]))
    .filter((a) => a.length === 2);
  if (pairs.length < 2) return 'Cross two elevations on both flanks to compare their steepness.';
  const low = pairs[0],
    high = pairs.at(-1),
    a = high[0].t - low[0].t,
    b = low[1].t - high[1].t;
  const which =
    Math.abs(a - b) < 0.002
      ? 'Both flanks are equally steep.'
      : 'The ' + (a < b ? 'start' : 'end') + ' flank is steeper.';
  return (
    'Between ' +
    low[0].h +
    ' and ' +
    high[0].h +
    ' m, the start-side run is ' +
    Math.round(a * 100) +
    '% of the path and the end-side run is ' +
    Math.round(b * 100) +
    '%. ' +
    which
  );
}
