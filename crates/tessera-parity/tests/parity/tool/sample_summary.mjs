// The figures a report quotes from one sampler run: the peak reading (largest total resident memory, earliest on a
// tie), the settled reading (the last sample taken in the 'settled' phase, or null when none was), and per kind the
// largest process count any sample saw. Every reading carries all four kinds, zeros included, so a report's columns
// never depend on what happened to be running.
const KINDS = ['node', 'client', 'server', 'builder'];

function reading({ atMs, phase, rows }) {
  const byKind = Object.fromEntries(KINDS.map((kind) => [kind, { count: 0, rssKb: 0 }]));
  for (const row of rows) {
    byKind[row.kind].count += 1;
    byKind[row.kind].rssKb += row.rssKb;
  }
  return {
    atMs,
    phase,
    count: rows.length,
    totalRssKb: rows.reduce((sum, row) => sum + row.rssKb, 0),
    byKind,
    processes: rows.map(({ pid, kind, rssKb, command }) => ({ pid, kind, rssKb, command })),
  };
}

export function sample_summary({ intervalMs, samples }) {
  const readings = samples.map(reading);
  const peak = readings.reduce((best, next) => (best === null || next.totalRssKb > best.totalRssKb ? next : best), null);
  const settled = readings.findLast((r) => r.phase === 'settled') ?? null;
  const maxCountByKind = Object.fromEntries(
    KINDS.map((kind) => [kind, Math.max(0, ...readings.map((r) => r.byKind[kind].count))]),
  );
  return { intervalMs, samples: samples.length, peak, settled, maxCountByKind };
}
