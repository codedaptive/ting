#!/usr/bin/env node
import { existsSync, realpathSync, writeFileSync } from 'node:fs';
import { parseArgs } from 'node:util';
import { setTimeout as wait } from 'node:timers/promises';
import { rss_sampler } from './rss_sampler.mjs';
import { sample_summary } from './sample_summary.mjs';

const USAGE = 'usage: rss_sample.mjs --match <path> [--match <path>...] --driver-pid <pid> --interval-ms <n>'
  + ' [--state-dir <dir>] (--run-ms <n> --settle-ms <n> | --stop <file> --out <file>)\n';

const SAMPLER_NUMBERS = { 'driver-pid': 1, 'interval-ms': 1 };
const TIMED_NUMBERS = { 'run-ms': 0, 'settle-ms': 0 };
const STOP_FILES = ['stop', 'out'];

function usage(problem) {
  process.stderr.write(`rss_sample: ${problem}\n${USAGE}`);
  process.exit(2);
}

function parsed() {
  const single = [...Object.keys(SAMPLER_NUMBERS), ...Object.keys(TIMED_NUMBERS), ...STOP_FILES, 'state-dir'];
  try {
    return parseArgs({
      options: {
        match: { type: 'string', multiple: true },
        ...Object.fromEntries(single.map((name) => [name, { type: 'string' }])),
      },
    }).values;
  } catch (error) {
    return usage(error.message);
  }
}

function numbers(values, leasts) {
  return Object.fromEntries(Object.entries(leasts).map(([name, least]) => {
    const value = values[name];
    if (value === undefined || !/^\d+$/.test(value) || Number(value) < least) {
      usage(`--${name} needs an integer of at least ${least}`);
    }
    return [name, Number(value)];
  }));
}

function with_real_paths(paths) {
  return [...new Set(paths.flatMap((path) => {
    try { return [path, realpathSync(path)]; } catch { return [path]; }
  }))];
}

function options() {
  const values = parsed();
  if (!values.match?.length) usage('--match is required');
  const given = (names) => names.some((name) => values[name] !== undefined);
  const untilStopped = given(STOP_FILES);
  if (untilStopped === given(Object.keys(TIMED_NUMBERS))) {
    usage('give either --run-ms and --settle-ms, or --stop and --out');
  }
  const common = { ...numbers(values, SAMPLER_NUMBERS), stateDir: values['state-dir'], untilStopped };
  if (!untilStopped) return { ...common, match: values.match, ...numbers(values, TIMED_NUMBERS) };
  for (const name of STOP_FILES) if (!values[name]) usage(`--${name} is required`);
  return { ...common, match: with_real_paths(values.match), stop: values.stop, out: values.out };
}

function driver_gone(pid) {
  try { process.kill(pid, 0); return false; } catch (error) { return error.code === 'ESRCH'; }
}

async function sample_timed(sampler, opts) {
  await sampler.start();
  await wait(opts['run-ms']);
  sampler.phase('settled');
  await wait(opts['settle-ms']);
  const { intervalMs, settledAtMs, samples } = await sampler.stop();
  process.stdout.write(`${JSON.stringify({ intervalMs, settledAtMs, summary: sample_summary({ intervalMs, samples }), samples })}\n`);
}

async function sample_until_stopped(sampler, opts) {
  await sampler.start();
  while (!existsSync(opts.stop)) {
    if (driver_gone(opts['driver-pid'])) throw new Error(`driver pid ${opts['driver-pid']} is gone`);
    await wait(opts['interval-ms']);
  }
  const { intervalMs, samples } = await sampler.stop();
  const summary = sample_summary({ intervalMs, samples });
  writeFileSync(opts.out, `${JSON.stringify({ intervalMs, summary, samples })}\n`);
  process.stdout.write(`${summary.peak.totalRssKb}\n`);
}

const opts = options();
const sampler = rss_sampler({
  match: opts.match, driverPid: opts['driver-pid'], intervalMs: opts['interval-ms'], stateDir: opts.stateDir,
});
try {
  await (opts.untilStopped ? sample_until_stopped : sample_timed)(sampler, opts);
} catch (error) {
  process.stderr.write(`rss_sample: ${error.message}\n`);
  process.exit(1);
}
