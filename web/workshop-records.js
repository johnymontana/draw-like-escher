// Preserve the original start-card attribution of historic flow notes.
// New trials refer to the actual ordered cards that the reader saw.
export function validateWorkshopRecords(settings, pages) {
  const ids = new Set(pages.map((p) => p.id));
  const uuid = (value) => typeof value === 'string' &&
    /^[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}$/i.test(value) &&
    /[1-9a-f]/i.test(value);
  const text = (value) => typeof value === 'string' && value.trim().length > 0;
  const coord = (p) => Array.isArray(p) && p.length === 2 && p.every(Number.isFinite);
  const tile = (r) => r && typeof r.rotate === 'boolean' && Array.isArray(r.points) &&
    r.points.every((p) => coord(p) && p.every((v) => Number.isInteger(v) && v>=-2 && v<=10));
  const distinct = (rows) => new Set(rows.map((r) => r.id)).size === rows.length;
  if (Object.hasOwn(settings,'tileStudies')) {
    const t = settings.tileStudies;
    if (!t || typeof t !== 'object' || Array.isArray(t) || (t.draft != null && !tile(t.draft)) ||
      (t.alternatives != null && (!Array.isArray(t.alternatives) ||
        !t.alternatives.every((r)=>tile(r) && uuid(r.id)) || !distinct(t.alternatives))))
      throw Error('The sketchbook has an invalid tile construction.');
  }
  if (Object.hasOwn(settings,'terrainProfiles')) {
    const profiles=settings.terrainProfiles;
    const mark = (m) => m && Number.isFinite(m.t) && m.t >= 0 && m.t <= 1 &&
      coord(m.site) && (m.kind === 'spot' ? m.h === 145 : m.kind === 'contour' && [100,110,120,130,140].includes(m.h));
    const survey = (r) => {
      if (!r || !coord(r.start) || !coord(r.end)) return false;
      if (!Object.hasOwn(r, 'marks')) return !Object.hasOwn(r,'revealed') && !Object.hasOwn(r,'id');
      return uuid(r.id) && typeof r.revealed === 'boolean' && Array.isArray(r.marks) && r.marks.every(mark);
    };
    if (!Array.isArray(profiles) || !profiles.every(survey) || !distinct(profiles.filter((r) => r.id)))
      throw Error('The sketchbook has an invalid terrain survey.');
  }
  if (Object.hasOwn(settings,'readerTrials')) {
    const rows=settings.readerTrials;
    if (!Array.isArray(rows) || !rows.every((r)=>r && uuid(r.id) && text(r.task) &&
      Array.isArray(r.cards) && r.cards.length>=3 && r.cards.length<=4 &&
      new Set(r.cards).size===r.cards.length && r.cards.every((id)=>ids.has(id)) &&
      Array.isArray(r.notes) && r.notes.every(text)) || !distinct(rows))
      throw Error('The sketchbook has an invalid reader trial.');
  }
}
