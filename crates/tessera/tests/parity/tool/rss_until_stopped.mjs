#!/usr/bin/env node
import { existsSync, realpathSync, writeFileSync } from 'node:fs';
import { parseArgs } from 'node:util';
import { setTimeout as wait } from 'node:timers/promises';
import { rss_sampler } from './rss_sampler.mjs';
import { sample_summary } from './sample_summary.mjs';

const USAGE = 'usage: rss_until_stopped.mjs --match <path> [--match <path>...] --driver-pid <pid> --interval-ms <n>'
  + ' --stop <file> --out <file>\n';

function usage(problem) {
  process.stderr.write(`rss_until_stopped: ${problem}\n${USAGE}`);
  process.exit(2);
}

function options() {
  let values;
  try {
    ({ values } = parseArgs({
      options: {
        match: { type: 'string', multiple: true },
        'driver-pid': { type: 'string' },
        'interval-ms': { type: 'string' },
        stop: { type: 'string' },
        out: { type: 'string' },
      },
    }));
  } catch (error) {
    usage(error.message);
  }
  if (!values.match?.length) usage('--match is required');
  for (const name of ['driver-pid', 'interval-ms']) {
    if (!/^\d+$/.test(values[name] ?? '') || Number(values[name]) < 1) usage(`--${name} needs a positive integer`);
  }
  for (const name of ['stop', 'out']) if (!values[name]) usage(`--${name} is required`);
  const match = new Set(values.match);
  for (const path of values.match) {
    try { match.add(realpathSync(path)); } catch {}
  }
  return {
    match: [...match], driverPid: Number(values['driver-pid']), intervalMs: Number(values['interval-ms']),
    stop: values.stop, out: values.out,
  };
}

function driverGone(pid) {
  try { process.kill(pid, 0); return false; } catch (error) { return error.code === 'ESRCH'; }
}

const opts = options();
const sampler = rss_sampler({ match: opts.match, driverPid: opts.driverPid, intervalMs: opts.intervalMs });
try {
  await sampler.start();
  while (!existsSync(opts.stop)) {
    if (driverGone(opts.driverPid)) throw new Error(`driver pid ${opts.driverPid} is gone`);
    await wait(opts.intervalMs);
  }
  const { intervalMs, samples } = await sampler.stop();
  const summary = sample_summary({ intervalMs, samples });
  writeFileSync(opts.out, `${JSON.stringify({ intervalMs, summary, samples })}\n`);
  process.stdout.write(`${summary.peak.totalRssKb}\n`);
} catch (error) {
  process.stderr.write(`rss_until_stopped: ${error.message}\n`);
  process.exit(1);
}
