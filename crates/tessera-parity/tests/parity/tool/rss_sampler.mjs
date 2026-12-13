// Samples the side's processes and their resident memory with ps, once at start(), then every intervalMs, and
// once more at stop(), tagging each sample with the phase the caller set ('run' until phase() says otherwise). A
// tick that comes while the previous ps is still running is skipped, never queued, so a slow ps under load stretches
// the interval instead of piling up runs. Rows are classified by process_kind against the driver's process group; rows it
// rejects are dropped, as is this process's own row (a CLI sampler's argv names the matched paths too).
import { ps_rows } from './ps_rows.mjs';
import { process_kind } from './process_kind.mjs';

export function rss_sampler({ match, driverPid, intervalMs, ps }) {
  const samples = [];
  let phase = 'run';
  let began;
  let timer;
  let inFlight = null;
  let failure = null;

  async function sample() {
    const atMs = Math.round(performance.now() - began);
    const taken = phase;
    const rows = await ps_rows(ps);
    const driver = rows.find((row) => row.pid === driverPid);
    if (!driver) throw new Error(`driver pid ${driverPid} is not in the ps output`);
    const context = { match, driverPid, driverPgid: driver.pgid };
    const kept = rows.flatMap((row) => {
      const kind = row.pid === process.pid ? null : process_kind(row, context);
      return kind === null ? [] : [{ ...row, kind }];
    });
    samples.push({ atMs, phase: taken, rows: kept });
  }

  function tick() {
    if (inFlight) return;
    inFlight = sample()
      .catch((error) => { failure ??= error; })
      .finally(() => { inFlight = null; });
  }

  return {
    async start() {
      began = performance.now();
      await sample();
      timer = setInterval(tick, intervalMs);
    },
    phase(name) {
      phase = name;
    },
    async stop() {
      clearInterval(timer);
      await inFlight;
      if (failure) throw failure;
      await sample();
      const settled = samples.findLast((s) => s.phase === 'settled');
      return { intervalMs, settledAtMs: settled ? settled.atMs : null, samples };
    },
  };
}
