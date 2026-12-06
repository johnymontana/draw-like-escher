const maxBytes = 128 * 1024 * 1024;
function canvas(w, h) {
  const c = document.createElement('canvas');
  c.width = w;
  c.height = h;
  return c;
}
export async function imageOf(blob) {
  const url = URL.createObjectURL(blob);
  try {
    const image = new Image();
    image.src = url;
    await image.decode();
    return image;
  } finally {
    URL.revokeObjectURL(url);
  }
}
export async function inspectPhoto(blob) {
  if (!(blob instanceof Blob) || !blob.size || blob.size > maxBytes)
    throw new Error('Choose one PNG or JPEG under 128 MiB.');
  const bytes = new Uint8Array(await blob.slice(0, 8).arrayBuffer());
  const png = [137, 80, 78, 71, 13, 10, 26, 10].every((v, i) => v === bytes[i]);
  const jpeg = bytes[0] === 255 && bytes[1] === 216 && bytes[2] === 255;
  if (!png && !jpeg) throw new Error('This file is not a PNG or JPEG photo.');
  let img;
  try {
    img = await imageOf(blob);
  } catch {
    throw new Error('The photo could not be decoded. Choose another image.');
  }
  return { ext: png ? 'png' : 'jpg', image: img };
}
export function validCorners(points) {
  if (
    !Array.isArray(points) ||
    points.length !== 4 ||
    Object.keys(points).length !== 4 ||
    !points.every(
      (p) =>
        Array.isArray(p) && p.length === 2 && p.every((v) => Number.isFinite(v) && v >= 0 && v <= 1)
    )
  )
    return false;
  let area = 0;
  for (let i = 0; i < 4; i++) {
    const [a, b, c] = [points[i], points[(i + 1) % 4], points[(i + 2) % 4]];
    if ((b[0] - a[0]) * (c[1] - b[1]) - (b[1] - a[1]) * (c[0] - b[0]) <= 0) return false;
    area += a[0] * b[1] - b[0] * a[1];
  }
  return area >= 0.02;
}
// Choose the four extreme bright border points; uncertain detections leave the photo as taken.
export function detectCorners(image) {
  const ratio = Math.min(1, 480 / Math.max(image.naturalWidth, image.naturalHeight));
  const w = Math.max(2, Math.round(image.naturalWidth * ratio)),
    h = Math.max(2, Math.round(image.naturalHeight * ratio));
  const ctx = canvas(w, h).getContext('2d', { willReadFrequently: true });
  ctx.drawImage(image, 0, 0, w, h);
  const data = ctx.getImageData(0, 0, w, h).data;
  const light = (x, y) => {
    const i = 4 * (y * w + x);
    return (data[i] * 3 + data[i + 1] * 6 + data[i + 2]) / 10;
  };
  const border = [];
  for (let x = 0; x < w; x += 4) border.push(light(x, 0), light(x, h - 1));
  for (let y = 0; y < h; y += 4) border.push(light(0, y), light(w - 1, y));
  border.sort((a, b) => a - b);
  const threshold = Math.max(90, border[Math.floor(border.length / 2)] + 30);
  const scores = [-Infinity, -Infinity, -Infinity, -Infinity],
    corners = new Array(4);
  for (let y = 1; y < h - 1; y += 2)
    for (let x = 1; x < w - 1; x += 2) {
      if (light(x, y) < threshold) continue;
      const p = [x / (w - 1), y / (h - 1)];
      [-p[0] - p[1], p[0] - p[1], p[0] + p[1], p[1] - p[0]].forEach((score, i) => {
        if (score > scores[i]) {
          scores[i] = score;
          corners[i] = p;
        }
      });
    }
  return corners.every(Boolean) && corners[0] && validCorners(corners) ? corners : null;
}
// Inverse-map each pixel of the straight page through the four source corners.
export async function framedPhoto(blob, points) {
  if (!validCorners(points)) throw new Error('Mark four corners clockwise around the page.');
  const image = await imageOf(blob);
  const scale = Math.min(1, 2400 / Math.max(image.naturalWidth, image.naturalHeight));
  const sw = Math.max(1, Math.round(image.naturalWidth * scale)),
    sh = Math.max(1, Math.round(image.naturalHeight * scale));
  const src = canvas(sw, sh).getContext('2d', { willReadFrequently: true });
  src.fillStyle = '#fff';
  src.fillRect(0, 0, sw, sh);
  src.drawImage(image, 0, 0, sw, sh);
  const pixels = src.getImageData(0, 0, sw, sh).data,
    p = points.map(([x, y]) => [x * (sw - 1), y * (sh - 1)]);
  const distance = (a, b) => Math.hypot(a[0] - b[0], a[1] - b[1]);
  const wide = (distance(p[0], p[1]) + distance(p[3], p[2])) / 2,
    high = (distance(p[1], p[2]) + distance(p[0], p[3])) / 2;
  const factor = Math.min(1, 1600 / Math.max(wide, high)),
    w = Math.max(1, Math.round(wide * factor)),
    h = Math.max(1, Math.round(high * factor));
  const dx = p[1][0] - p[2][0],
    dy = p[1][1] - p[2][1],
    ex = p[3][0] - p[2][0],
    ey = p[3][1] - p[2][1];
  const fx = p[0][0] - p[1][0] + p[2][0] - p[3][0],
    fy = p[0][1] - p[1][1] + p[2][1] - p[3][1];
  const det = dx * ey - ex * dy,
    g = (fx * ey - ex * fy) / det,
    k = (dx * fy - fx * dy) / det;
  const a = p[1][0] * (1 + g) - p[0][0],
    b = p[3][0] * (1 + k) - p[0][0],
    c = p[0][0];
  const d = p[1][1] * (1 + g) - p[0][1],
    e = p[3][1] * (1 + k) - p[0][1],
    f = p[0][1];
  const out = canvas(w, h),
    ctx = out.getContext('2d'),
    result = ctx.createImageData(w, h);
  for (let y = 0; y < h; y++)
    for (let x = 0; x < w; x++) {
      const u = (x + 0.5) / w,
        v = (y + 0.5) / h,
        z = g * u + k * v + 1;
      const X = Math.max(0, Math.min(sw - 1, (a * u + b * v + c) / z)),
        Y = Math.max(0, Math.min(sh - 1, (d * u + e * v + f) / z));
      const x0 = Math.floor(X),
        y0 = Math.floor(Y),
        x1 = Math.min(sw - 1, x0 + 1),
        y1 = Math.min(sh - 1, y0 + 1),
        rx = X - x0,
        ry = Y - y0;
      const idx = 4 * (y * w + x);
      for (let ch = 0; ch < 3; ch++) {
        const sample = (cx, cy) => pixels[4 * (cy * sw + cx) + ch];
        result.data[idx + ch] =
          (1 - ry) * ((1 - rx) * sample(x0, y0) + rx * sample(x1, y0)) +
          ry * ((1 - rx) * sample(x0, y1) + rx * sample(x1, y1));
      }
      result.data[idx + 3] = 255;
    }
  ctx.putImageData(result, 0, 0);
  return new Promise((resolve, reject) =>
    out.toBlob(
      (value) => (value ? resolve(value) : reject(new Error('Could not straighten this page.'))),
      'image/jpeg',
      0.92
    )
  );
}
