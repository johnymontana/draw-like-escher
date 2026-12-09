// Private record IDs belong in the fragment, which the browser omits from HTTP.
const privateQueryKeys = ['page', 'earlier', 'flow'];
const privateViews = new Set(['page', 'choose', 'compare']);

export function localRoute(input, base = location.origin) {
  const url = new URL(input, base);
  const parts = url.pathname.split('/').filter(Boolean);
  const fragment = new URLSearchParams(url.hash.slice(1));
  let changed = false;
  if (parts[0] === 'sketchbook' && privateViews.has(parts[1]) && parts.length > 2) {
    fragment.delete('drawing');
    for (const part of parts.slice(2)) fragment.append('drawing', decodeURIComponent(part));
    url.pathname = '/sketchbook/' + parts[1];
    changed = true;
  }
  if (parts[0] === 'bench') for (const key of privateQueryKeys) {
    if (url.searchParams.has(key)) {
      fragment.set(key, url.searchParams.get(key));
      url.searchParams.delete(key);
      changed = true;
    }
  }
  if (changed) url.hash = fragment.toString();
  return url.pathname + url.search + url.hash;
}

export function routeParts(url = location) {
  const parts = url.pathname.split('/').filter(Boolean).map(decodeURIComponent);
  if (parts[0] === 'sketchbook' && privateViews.has(parts[1]))
    parts.push(...new URLSearchParams(url.hash.slice(1)).getAll('drawing'));
  return parts;
}

export function routeQuery(url = location) {
  const query = new URLSearchParams(url.search);
  if (url.pathname.startsWith('/bench/')) {
    const fragment = new URLSearchParams(url.hash.slice(1));
    for (const key of privateQueryKeys) if (fragment.has(key)) query.set(key, fragment.get(key));
  }
  return query;
}
