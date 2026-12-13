#!/usr/bin/env node
// Runs the RSS sampler beside any run: samples for --run-ms in the 'run' phase, then for --settle-ms in the
// 'settled' phase, and prints one JSON object { intervalMs, settledAtMs, summary, samples } to stdout, where
// summary is sample_summary's figures (peak, settled, counts). A run that has already ended can pass --run-ms 0.
//
// Usage: rss_sample.mjs --match <path> [--match <path>...] --driver-pid <pid> --interval-ms <n> --run-ms <n>
//        --settle-ms <n>
// Exit: 0 printed, 1 a sampling error (stderr says which), 2 a usage error.
// Node built-ins only.
import { parseArgs } from 'node:util';
import { setTimeout as wait } from 'node:timers/promises';
import { rss_sampler } from './rss_sampler.mjs';
import { sample_summary } from './sample_summary.mjs';

const USAGE = 'usage: rss_sample.mjs --match <path> [--match <path>...] --driver-pid <pid> --interval-ms <n>'
  + ' --run-ms <n> --settle-ms <n>\n';

// Each numeric option with the least value it accepts: a pid and an interval must be positive, waits may be 0.
const NUMBERS = { 'driver-pid': 1, 'interval-ms': 1, 'run-ms': 0, 'settle-ms': 0 };

function usage(problem) {
  process.stderr.write(`rss_sample: ${problem}\n${USAGE}`);
  process.exit(2);
}

function options() {
  let values;
  try {
    ({ values } = parseArgs({
      options: {
        match: { type: 'string', multiple: true },
        ...Object.fromEntries(Object.keys(NUMBERS).map((name) => [name, { type: 'string' }])),
      },
    }));
  } catch (error) {
    usage(error.message);
  }
  if (!values.match?.length) usage('--match is required');
  const numbers = {};
  for (const [name, least] of Object.entries(NUMBERS)) {
    const value = values[name];
    if (value === undefined || !/^\d+$/.test(value) || Number(value) < least) {
      usage(`--${name} needs an integer of at least ${least}`);
    }
    numbers[name] = Number(value);
  }
  return { match: values.match, ...numbers };
}

const opts = options();
const sampler = rss_sampler({ match: opts.match, driverPid: opts['driver-pid'], intervalMs: opts['interval-ms'] });
try {
  await sampler.start();
  await wait(opts['run-ms']);
  sampler.phase('settled');
  await wait(opts['settle-ms']);
  const { intervalMs, settledAtMs, samples } = await sampler.stop();
  process.stdout.write(`${JSON.stringify({ intervalMs, settledAtMs, summary: sample_summary({ intervalMs, samples }), samples })}\n`);
} catch (error) {
  process.stderr.write(`rss_sample: ${error.message}\n`);
  process.exit(1);
}
