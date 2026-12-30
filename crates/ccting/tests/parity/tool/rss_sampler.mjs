import { ps_rows } from './ps_rows.mjs';
import { process_kind } from './process_kind.mjs';
import { runs_in_state_dir } from './runs_in_state_dir.mjs';

export function rss_sampler({ match, driverPid, intervalMs, ps, stateDir }) {
  const samples = [];
  let phase = 'run';
  let began;
  let timer;
  let inFlight = null;
  let failure = null;

  async function sample() {
    const atMs = Math.round(performance.now() - began);
    const taken = phase;
    const rows = await ps_rows(ps, { environment: stateDir !== undefined });
    const driver = rows.find((row) => row.pid === driverPid);
    if (!driver) throw new Error(`driver pid ${driverPid} is not in the ps output`);
    const context = { match, driverPid, driverPgid: driver.pgid };
    const kept = rows.flatMap(({ environment, ...row }) => {
      const kind = row.pid === process.pid ? null : process_kind(row, context);
      if (kind === null || (stateDir !== undefined && !runs_in_state_dir(environment, stateDir))) return [];
      return [{ ...row, kind }];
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
