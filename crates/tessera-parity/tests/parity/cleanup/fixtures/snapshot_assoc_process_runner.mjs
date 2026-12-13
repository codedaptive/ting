// Controlled runner for tool/process_snapshot.mjs (argv: <process_snapshot.mjs path> <case>). The ps child is a scripted
// execFileSync, installed on the CommonJS builtin before the ESM import; the clock is virtual; the budget and the liveness
// probe are scripted and counted. It prints only the safe annotation, the label of the Error that escaped, call counts and
// the ordered call sequence. No Error message and no secret value is printed.
import { createRequire, syncBuiltinESMExports } from 'node:module';
import { pathToFileURL } from 'node:url';

const [snapshotPath, caseName] = process.argv.slice(2);
const SECRET_TAIL = process.env.SNAP_ASSOC_SECRET_TAIL ?? '';
const SECRET_STDERR = process.env.SNAP_ASSOC_SECRET_STDERR ?? '';
const ANNOTATION = Symbol.for('parity.stop.snapshot-diagnostic');
const DEADLINE = 'stop deadline exhausted';
const ROW = 'Mon Nov  3 10:00:00 2026 501 S node /fork/dist/bin/codegraph.js hold server /fork/state respond'
  + ` PARITY_STATE=/fork/state PARITY_HOME=/fork/home SNAP_ASSOC_TAIL=${SECRET_TAIL}\n`;

let now = 0;
Object.defineProperty(globalThis, 'performance', { configurable: true, value: { now: () => now } });

const labels = new Map();
const named = (label, value) => {
  labels.set(value, label);
  return value;
};
const label = value => labels.get(value) ?? 'other';
const deadline = tag => named(tag, new Error(DEADLINE));

function childError(n, outcome) {
  const cause = named(`C${n}`, { reason: 'child cause' });
  const error = named(`X${n}`, new Error(`ps child failed: ${SECRET_STDERR}`, { cause }));
  if (outcome === 'timeout') Object.assign(error, { code: 'ETIMEDOUT', signal: 'SIGKILL', status: null });
  else Object.assign(error, { status: 1, signal: null });
  return error;
}

const ok = () => ({ outcome: 'success', ms: 7 });
const timeout = n => ({ outcome: 'timeout', ms: 2000, error: childError(n, 'timeout') });
const exit = n => ({ outcome: 'exit1', ms: 5, error: childError(n, 'exit') });

// exhaustAt: the 1-based budget call that starts failing; every later call fails too, with errors[] in order.
const CASES = {
  'alloc-after-first': { exhaustAt: 4, errors: [deadline('E')], steps: [ok()] },
  'timeout-then-liveness': { exhaustAt: 4, errors: [deadline('E')], steps: [timeout(1)] },
  'timeout-then-allocation': { exhaustAt: 5, errors: [deadline('E')], steps: [timeout(1)] },
  'success-then-post-and-catch': { exhaustAt: 3, errors: [deadline('A'), deadline('B')], steps: [ok()] },
  'exit-then-catch-deadline': { exhaustAt: 3, errors: [deadline('D')], steps: [exit(1)] },
  'timeout-then-catch-deadline': { exhaustAt: 3, errors: [deadline('D')], steps: [timeout(1)] },
  'timeout-twice': { steps: [timeout(1), timeout(2)] },
  'exit-once': { steps: [exit(1)] },
};

const CASE = CASES[caseName];
if (!CASE) {
  process.stderr.write('unknown case\n');
  process.exit(2);
}

const steps = [...CASE.steps];
const events = [];
let budgetCalls = 0;
let execCalls = 0;
let aliveCalls = 0;

function exec(_file, _args, options) {
  execCalls += 1;
  const step = steps.shift();
  if (!step) {
    events.push(`X:unplanned:${options.timeout}`);
    throw new Error('unplanned ps invocation');
  }
  events.push(`X:${step.outcome}:${options.timeout}`);
  now += step.ms;
  if (step.error) throw step.error;
  return ROW;
}

function budget(cap) {
  budgetCalls += 1;
  const name = cap === undefined ? 'B' : `B${cap}`;
  if (CASE.exhaustAt !== undefined && budgetCalls >= CASE.exhaustAt) {
    const error = CASE.errors[Math.min(budgetCalls - CASE.exhaustAt, CASE.errors.length - 1)];
    events.push(`${name}!${label(error)}`);
    throw error;
  }
  events.push(name);
  return Math.min(cap ?? 20000, 20000);
}

process.kill = (_pid, signal) => {
  if (signal !== 0) throw new Error('only the liveness probe is modelled');
  aliveCalls += 1;
  events.push('K');
  return true;
};

const require = createRequire(import.meta.url);
require('node:child_process').execFileSync = exec;
syncBuiltinESMExports();

const { process_snapshot } = await import(pathToFileURL(snapshotPath).href);
let thrown;
try {
  process_snapshot(process.pid, budget);
} catch (error) {
  thrown = error;
}

process.stdout.write([
  `annotation=${thrown?.[ANNOTATION] ?? 'none'}`,
  `thrown=${thrown === undefined ? 'none' : label(thrown)}`,
  `thrown_cause=${thrown?.cause === undefined ? 'none' : label(thrown.cause)}`,
  `budget_calls=${budgetCalls}`,
  `exec_calls=${execCalls}`,
  `alive_calls=${aliveCalls}`,
  `sequence=${events.join(',')}`,
].join('\n') + '\n');
