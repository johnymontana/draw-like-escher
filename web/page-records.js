// Page metadata is keyed by stable drawing identity throughout editing and exchange.
export function validObservationDate(value) {
  if (typeof value !== 'string' || !/^\d{4}-\d{2}-\d{2}$/.test(value)) return false;
  const date = new Date(value + 'T00:00:00Z');
  return !Number.isNaN(date.valueOf()) && date.toISOString().slice(0, 10) === value;
}

export function compareOrder(first, second) {
  const byDate =
    first.observation_date &&
    second.observation_date &&
    first.observation_date !== second.observation_date;
  const order = byDate
    ? first.observation_date.localeCompare(second.observation_date)
    : first.captured_at_ms - second.captured_at_ms || first.id.localeCompare(second.id);
  const pages = order < 0 ? [first, second] : [second, first];
  const basis = byDate
    ? 'Ordered by observation date.'
    : first.observation_date && second.observation_date
      ? 'Observed on the same day. Displayed in recording order; the visit sequence is unknown.'
      : 'Displayed in recording order. Observation order is unknown without two distinct field dates.';
  return { pages, basis };
}

export function comparisonEligibility(a, b, rehearsal) {
  return a.skill_id === b.skill_id && !rehearsal(a) && !rehearsal(b);
}

export function checkLabel(c) {
  return c.label || c.id.replace(/-/g, ' ');
}

export function supportingCriteria(lesson, step) {
  if (step.id !== lesson.transfer.id || !step.supporting_criteria) return [];
  return step.supporting_criteria
    .map((id) => lesson.criteria.find((c) => c.id === id))
    .filter(Boolean);
}

// Source bytes never belong in these records. An image-linked reading can identify a retired attachment.
export function pictureIdentity(p) {
  return p.media ? JSON.stringify([p.media.digest, p.framing || null]) : null;
}

// The removal preview and commit use the same reconciliation rules.
export function referencesAfterDeletion(settings, id) {
  const next = structuredClone(settings);
  const counts = {};
  function removeRows(key, test) {
    if (!Array.isArray(next[key])) return;
    const remaining = next[key].filter((row) => !test(row));
    if (remaining.length < next[key].length) counts[key] = next[key].length - remaining.length;
    next[key] = remaining;
  }
  removeRows('edition', (value) => value === id);
  removeRows('flows', (flow) => flow.includes(id));
  removeRows('readerTrials', (trial) => trial.cards.includes(id));
  removeRows('comparisons', (n) => n.earlier === id || n.later === id);
  removeRows('revisionNotes', (n) => n.earlier === id || n.later === id);
  const reviews = new Set(
    (next.coachReviews || []).filter((r) => r.attempt === id).map((r) => r.id)
  );
  removeRows('coachReviews', (r) => reviews.has(r.id));
  for (const [rid, linked] of Object.entries(next.coachRevisions || {})) {
    if (reviews.has(rid)) {
      delete next.coachRevisions[rid];
      counts.coachRevisions = (counts.coachRevisions || 0) + linked.length;
    } else if (linked.includes(id)) {
      next.coachRevisions[rid] = linked.filter((v) => v !== id);
      counts.coachRevisions = (counts.coachRevisions || 0) + 1;
    }
  }
  if (next.readerNotes && Object.hasOwn(next.readerNotes, id)) {
    counts.readerNotes = next.readerNotes[id].length;
    delete next.readerNotes[id];
  }
  for (const key of Object.keys(next.reviewExchange || {})) {
    if (!key.split('/').includes(id)) continue;
    counts.reviewExchange = (counts.reviewExchange || 0) + 1;
    delete next.reviewExchange[key];
  }
  return { settings: next, counts };
}
