#!/usr/bin/env node
// Measures N concurrent agent sessions on one side: starts them all at once on a cold corpus, each asking
// explore until an answer counts, while the RSS sampler records the side's processes; once every session has
// answered or failed it marks the sampler 'settled', waits --settle-ms, stops it, closes the kept-alive stdio
// sessions and writes one JSON record (per-session results, cold-index times from the run's start to each answer,
// the sampler's summary and its raw samples).
// Ting's sessions are `botlink call --http` to its one machine server; the fork's and upstream's are kept-alive
// `serve --mcp` launchers. Upstream never indexes from MCP, so its run passes --init (`init -y .` once, timed as
// initMs; when it outlasts --deadline-s its launcher and the launcher's descendants are SIGKILLed, and the run exits 1).
// Each figure's origin: coldIndexMs and each result's answeredAtMs count from the run's start, before --init, so on
// every side they span the whole cold index; a result's firstAnswerMs counts from that session's own spawn, after
// --init; settledAtMs counts from the sampler's start, just before the run's.
// The driver never stops the side's daemon or server: the caller stops them afterwards (`tool/tool.sh tessera stop` or
// `fork stop`; the adapter has no upstream side).
//
// Usage: many_sessions.mjs --side ting|fork|upstream --sessions N --corpus <dir> --query <text> --out <file.json>
//        [--interval-ms 500] [--settle-ms 30000] [--deadline-s 1800] [--poll-ms 2000] [--pending <regex>] [--init]
// Environment: PARITY_STATE (absolute), PARITY_HOME; ting TESSERA_BIN, fork PARITY_FORK, upstream PARITY_UPSTREAM;
// optional PARITY_PS (the ps of the sampler and of the deadline kill).
// Exit: 0 every session answered, 1 one did not (or init failed or outlasted
//       --deadline-s, or sampling failed), 2 a usage error or a refusal.
// Node built-ins only.
import { spawn } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { setTimeout as wait } from 'node:timers/promises';
import { many_sessions_args } from './many_sessions_args.mjs';
import { side_launch } from './side_launch.mjs';
import { ting_session } from './ting_session.mjs';
import { stdio_session } from './stdio_session.mjs';
import { ps_rows } from './ps_rows.mjs';
import { rss_sampler } from './rss_sampler.mjs';
import { sample_summary } from './sample_summary.mjs';

// The longest state dir whose `<state>/server.sock` still fits Ting's 100-byte socket path limit (100 - 12).
const MAX_STATE_BYTES = 88;
const MB = 1024;
// How much of init's stderr a failure keeps: the end, where the error is.
const STDERR_TAIL = 4096;

function refuse(problem) {
  process.stderr.write(`many_sessions: ${problem}\n`);
  process.exit(2);
}

// Why this run must not start, or null: a Ting state dir too long for `server.sock`, a missing corpus, or a corpus
// already holding the side's index when the run is meant to measure a cold index.
function refusal(opts, launch, env) {
  if (opts.side === 'ting' && Buffer.byteLength(env.PARITY_STATE) > MAX_STATE_BYTES) {
    return `PARITY_STATE is longer than ${MAX_STATE_BYTES} bytes: ${env.PARITY_STATE}`;
  }
  if (!fs.statSync(opts.corpus, { throwIfNoEntry: false })?.isDirectory()) return `no corpus at ${opts.corpus}`;
  const warm = opts.init ? undefined : launch.indexDirs.map((dir) => path.join(opts.corpus, dir)).find(fs.existsSync);
  return warm ? `not cold: ${warm} exists` : null;
}

function median(sorted) {
  const mid = Math.floor(sorted.length / 2);
  return sorted.length % 2 ? sorted[mid] : Math.round((sorted[mid - 1] + sorted[mid]) / 2);
}

function coldIndexMs(results) {
  const times = results.filter((r) => r.answered).map((r) => r.answeredAtMs).sort((a, b) => a - b);
  return times.length ? { min: times[0], median: median(times), max: times.at(-1) } : null;
}

function summaryLine(opts, results, summary) {
  const mb = (reading) => (reading ? `${Math.round(reading.totalRssKb / MB)} MB` : 'none');
  const counts = Object.entries(summary.peak.byKind).map(([kind, { count }]) => `${kind} ${count}`).join(', ');
  const answered = results.filter((r) => r.answered).length;
  return `${opts.side}: answered ${answered}/${opts.sessions}; total RSS peak ${mb(summary.peak)} (${counts}),`
    + ` settled ${mb(summary.settled)}\n`;
}

// Sends `signal` to `pid`; a process already gone is skipped.
function signalPid(pid, signal) {
  try {
    process.kill(pid, signal);
  } catch (error) {
    if (error.code !== 'ESRCH') throw error;
  }
}

// The pids ps shows under `rootPid` (itself included), walked by parent link.
function descendants(rows, rootPid) {
  const tree = [rootPid];
  for (let i = 0; i < tree.length; i += 1) {
    tree.push(...rows.filter((row) => row.ppid === tree[i]).map((row) => row.pid));
  }
  return tree;
}

// SIGKILLs `rootPid` and every descendant. It first SIGSTOPs the tree, snapshot after snapshot, until a snapshot shows
// no pid it has not stopped: a stopped process cannot fork, so the set stops growing and no child forked between a
// snapshot and the kill escapes. A stopped process does not exit, so the parent links the next walk follows still hold.
async function killTree(rootPid) {
  const stopped = new Set();
  for (;;) {
    const fresh = descendants(await ps_rows(process.env.PARITY_PS), rootPid).filter((pid) => !stopped.has(pid));
    if (!fresh.length) break;
    for (const pid of fresh) {
      signalPid(pid, 'SIGSTOP');
      stopped.add(pid);
    }
  }
  for (const pid of stopped) signalPid(pid, 'SIGKILL');
}

// Runs `init -y .` in the corpus and returns how long it took. It settles on the launcher's exit, not on its pipes
// closing, since upstream's npm-shim.js runs the real CLI as a child that inherits them. At the deadline it SIGKILLs the
// launcher and its descendants, so no orphaned init keeps indexing the corpus, and fails. Not detached: the sampler
// counts init's processes by the driver's process group.
async function init(opts, launch) {
  const began = performance.now();
  const child = spawn(launch.program, [...launch.prefix, 'init', '-y', '.'],
    { cwd: opts.corpus, env: launch.env, stdio: ['ignore', 'pipe', 'pipe'] });
  let stderr = '';
  child.stdout.resume();
  child.stderr.on('data', (chunk) => { stderr = (stderr + chunk).slice(-STDERR_TAIL); });
  const exit = await new Promise((resolve, reject) => {
    const timer = setTimeout(() => resolve(null), opts.deadlineMs);
    child.on('error', (error) => { clearTimeout(timer); reject(error); });
    child.on('exit', (code, signal) => { clearTimeout(timer); resolve(code ?? signal); });
  });
  if (exit === null) {
    await killTree(child.pid);
    throw new Error(`init did not finish within ${opts.deadlineMs / 1000} s`);
  }
  if (exit !== 0) throw new Error(`init exited ${exit}: ${stderr.trim()}`);
  return Math.round(performance.now() - began);
}

async function measure(opts, launch, sampler) {
  const startedAt = new Date().toISOString();
  const runStart = performance.now();
  const initMs = opts.init ? await init(opts, launch) : null;
  const start = opts.side === 'ting'
    ? (o) => ({ answered: ting_session(launch, o), close: async () => {} })
    : (o) => stdio_session(launch, o);
  const { corpus, query, pollMs, deadlineMs, pending } = opts;
  const sessions = Array.from({ length: opts.sessions }, (_, index) =>
    start({ index, corpus, query, pollMs, deadlineMs, pending, runStart }));
  try {
    const results = await Promise.all(sessions.map((s) => s.answered));
    sampler.phase('settled');
    await wait(opts.settleMs);
    const { intervalMs, settledAtMs, samples } = await sampler.stop();
    return { startedAt, initMs, intervalMs, settledAtMs, results, samples };
  } finally {
    await Promise.all(sessions.map((s) => s.close()));
  }
}

let opts;
let launch;
try {
  opts = many_sessions_args(process.argv.slice(2));
  launch = side_launch(opts.side, process.env);
} catch (error) {
  refuse(error.message);
}
const problem = refusal(opts, launch, process.env);
if (problem) refuse(problem);

const sampler = rss_sampler({ match: launch.match, driverPid: process.pid, intervalMs: opts.intervalMs, ps: process.env.PARITY_PS });
try {
  await sampler.start();
  const run = await measure(opts, launch, sampler);
  const summary = sample_summary({ intervalMs: run.intervalMs, samples: run.samples });
  const record = {
    side: opts.side,
    sessions: opts.sessions,
    corpus: opts.corpus,
    query: opts.query,
    startedAt: run.startedAt,
    initMs: run.initMs,
    intervalMs: run.intervalMs,
    settledAtMs: run.settledAtMs,
    settleMs: opts.settleMs,
    results: run.results,
    coldIndexMs: coldIndexMs(run.results),
    summary,
    samples: run.samples,
  };
  fs.writeFileSync(opts.out, `${JSON.stringify(record)}\n`);
  process.stdout.write(summaryLine(opts, run.results, summary));
  process.exitCode = run.results.every((r) => r.answered) ? 0 : 1;
} catch (error) {
  process.stderr.write(`many_sessions: ${error.message}\n`);
  // The sampler's timer may still be running after a failed init or ps; exit stops it.
  process.exit(1);
}
