// Controlled runner for tool/stop_owned.mjs's post-signal polling (argv: <test root> <case>). The test root holds copies of
// the real stop_owned.mjs, process_identity.mjs, process_snapshot.mjs, stop_budget.mjs and bin/safe_path.mjs in their
// relative layout. OS calls are mocked, so nothing here proves physical process exit: execFileSync('ps') returns scripted
// Darwin rows or throws scripted child errors, and process.kill answers signal-0 probes from the script and records TERM
// and KILL without forwarding them; the pids are synthetic. The stop runs on a logical clock passed with --test-clock, and
// normally each 40 ms poll sleep advances it by that delay: polls start at 0 through 720 ms, giving 19 per full window.
// The budget-exhaustion case instead advances the last sleep past the budget.
//
// Test-only instrumentation, which the modules under test do not see:
// - A module load hook serves a wrapper at tool/process_identity.mjs that calls the real file (loaded as ?real) and
//   records each call's role, options and result kind.
// - WeakSet.prototype.add is wrapped: an unreadable-row Error added to any WeakSet (process_snapshot's private brand) gets
//   the next tag number, in creation order.
// - Object.prototype gets an accessor for the stop's annotation symbol. Writing the annotation installs an own accessor on
//   that error; reading it (only stop_owned's top-level catch reads it) records the object read. reported_tag is that
//   object's brand tag, so the reported error's identity is checked by tag, not by equal text.
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { spawnSync } from 'node:child_process';
import { createRequire, registerHooks, syncBuiltinESMExports } from 'node:module';
import { pathToFileURL } from 'node:url';

const [root, caseName] = process.argv.slice(2);
const ANNOTATION = Symbol.for('parity.stop.snapshot-diagnostic');
const IDENTITY = Symbol.for('parity.stop_poll.identity');
const NOW = Symbol.for('parity.stop_poll.now');
const PIDS = { server: 2147480011, builder: 2147480012 };
const ROLE_OF = new Map(Object.entries(PIDS).map(([role, pid]) => [pid, role]));
const state = path.join(root, 'state');
const home = path.join(root, 'home');
const fork = path.join(root, 'fork');
const LSTART = 'Mon Nov  3 10:00:00 2026';
const row = role => `${LSTART} ${process.getuid()} S node ${fork}/dist/bin/codegraph.js hold ${role} ${state} respond PARITY_STATE=${state} PARITY_HOME=${home}\n`;
// Lowercase state: rejected by the ROW grammar while nonempty, so process_snapshot brands the error.
const DECOY = 'Tue Nov  4 09:00:00 2026 999 s node /decoy/bin/decoy.js hold decoy /decoy/state respond PARITY_STATE=/decoy/state\n';

// One template per identity lookup: its signal-0 answers and its ps steps, in call order. A post-signal branded lookup
// takes the two attempts' liveness checks and the attempt-2 native probe; a lookup without post-signal context skips the probe.
const STEPS = {
  owned: { kills: ['alive'], execs: ['good', 'good'] },
  branded: { kills: ['alive', 'alive', 'alive'], execs: ['decoy', 'decoy'] },
  'branded-unprobed': { kills: ['alive', 'alive'], execs: ['decoy', 'decoy'] },
  // The attempt-2 native probe answers alive and moves the clock past the 20 s budget.
  'branded-exhausting': { kills: ['alive', 'alive', 'alive-exhaust'], execs: ['decoy', 'decoy'] },
  exited: { kills: ['alive', 'esrch'], execs: ['exit'] },
  absent: { kills: ['esrch'], execs: [] },
  timeout: { kills: ['alive', 'alive'], execs: ['timeout', 'timeout'] },
};
const n = (step, count) => Array(count).fill(step);
// Initial server, initial builder, the server's pre-TERM check; then the builder's final-builder, pre-TERM, post-TERM.
const PREFIX = ['owned', 'owned', 'owned'];
const BUILDER_EXITS = ['owned', 'owned', 'absent'];
const TERM_IGNORED = [...n('owned', 19), 'owned'];
const CASES = {
  'term-branded-then-exit': [...PREFIX, ...n('branded', 3), 'exited', ...BUILDER_EXITS],
  'term-window-branded-pre-kill-branded': [...PREFIX, ...n('branded', 19), 'branded-unprobed'],
  'kill-window-branded': [...PREFIX, ...TERM_IGNORED, ...n('branded', 19)],
  'kill-run-broken-by-live': [...PREFIX, ...TERM_IGNORED, ...n('branded', 3), 'owned', ...n('branded', 15)],
  'term-timeout': [...PREFIX, 'timeout'],
  'term-branded-budget-exhausted': [...PREFIX, 'branded', 'branded', 'branded-exhausting'],
  'kill-window-budget-exhausted-at-end': [...PREFIX, ...TERM_IGNORED, ...n('branded', 19)],
  'precheck-gone-then-branded': ['owned', 'owned', 'absent', 'branded-unprobed'],
};
// The 1-based poll sleep that moves the clock past the budget instead of by its delay.
const EXHAUST_AT_SLEEP = { 'kill-window-budget-exhausted-at-end': 38 };
const SCRIPT = CASES[caseName];
if (!SCRIPT) {
  process.stderr.write('unknown case\n');
  process.exit(2);
}

for (const [role, pid] of Object.entries(PIDS)) fs.writeFileSync(path.join(state, `${role}.pid`), JSON.stringify({ pid }));
Object.assign(process.env, { PARITY_FORK: fork, PARITY_STATE: state, PARITY_HOME: home });

let clock = 1000;
globalThis[NOW] = () => clock;
const clockModule = path.join(root, 'test_clock.mjs');
fs.writeFileSync(clockModule, `export const now = () => globalThis[Symbol.for('parity.stop_poll.now')]();\n`);

// Captured before process.kill is replaced, so absence checks see Node's native ESRCH shape.
function nativeEsrch() {
  const child = spawnSync('/usr/bin/true');
  try {
    process.kill(child.pid, 0);
  } catch (error) {
    if (error?.code === 'ESRCH' && error.syscall === 'kill' && error.errno === -os.constants.errno.ESRCH) return error;
  }
  process.stderr.write('could not capture a native ESRCH from process.kill\n');
  process.exit(2);
}
const NATIVE_ESRCH = nativeEsrch();

const events = [];
const options = [];
const counts = { observations: 0, ps: 0, probes: 0, term: 0, kill: 0, unplanned: 0, leftover: 0 };
const sleeps = [];
let current = { kills: [], execs: [] };

const tags = new WeakMap();
let branded = 0;
const realAdd = WeakSet.prototype.add;
WeakSet.prototype.add = function add(value) {
  if (value instanceof Error && /^unreadable process row for \d+$/.test(value.message)) tags.set(value, ++branded);
  return realAdd.call(this, value);
};
const reads = [];
Object.defineProperty(Object.prototype, ANNOTATION, {
  configurable: true,
  get() {
    reads.push(this);
    return undefined;
  },
  set(value) {
    let stored = value;
    Object.defineProperty(this, ANNOTATION, {
      configurable: true,
      get() {
        reads.push(this);
        return stored;
      },
      set(next) {
        stored = next;
      },
    });
  },
});

process.kill = (pid, signal) => {
  const role = ROLE_OF.get(pid)?.[0] ?? '?';
  if (signal === 'SIGTERM' || signal === 'SIGKILL') {
    counts[signal === 'SIGTERM' ? 'term' : 'kill'] += 1;
    events.push(`${signal.slice(3)}:${role}`);
    return true;
  }
  counts.probes += 1;
  const step = signal === 0 ? current.kills.shift() : undefined;
  if (step === 'alive') return true;
  if (step === 'alive-exhaust') {
    clock += 20000;
    return true;
  }
  if (step === 'esrch') throw NATIVE_ESRCH;
  counts.unplanned += 1;
  throw new Error('unplanned process.kill');
};

function childError(kind) {
  const error = new Error('ps child failed');
  return Object.assign(error, kind === 'timeout' ? { code: 'ETIMEDOUT', signal: 'SIGKILL', status: null } : { status: 1, signal: null });
}

const require = createRequire(import.meta.url);
require('node:child_process').execFileSync = (_file, args) => {
  counts.ps += 1;
  const role = ROLE_OF.get(Number(args[args.indexOf('-p') + 1]));
  const step = current.execs.shift();
  if (step === 'good' && role) return row(role);
  if (step === 'decoy') return DECOY;
  if (step === 'exit' || step === 'timeout') throw childError(step);
  counts.unplanned += 1;
  throw new Error('unplanned ps invocation');
};
syncBuiltinESMExports();

const realSetTimeout = setTimeout;
globalThis.setTimeout = (callback, delay) => {
  sleeps.push(delay);
  clock += EXHAUST_AT_SLEEP[caseName] === sleeps.length ? 20000 : delay;
  return realSetTimeout(callback, 0);
};

const OPTION = o => `${o?.postSignalOwned === true ? 'T' : 'F'}${o?.unobservedOnUnmatchedRow === true ? 'U' : ''}`;
globalThis[IDENTITY] = (real, pid, role, context, budget, callOptions) => {
  counts.observations += 1;
  options.push(OPTION(callOptions));
  const template = STEPS[SCRIPT[counts.observations - 1]] ?? { kills: [], execs: [] };
  current = { kills: [...template.kills], execs: [...template.execs] };
  const token = `${role[0]}:`;
  try {
    const result = real(pid, role, context, budget, callOptions);
    events.push(token + (result?.kind ?? 'none'));
    return result;
  } catch (error) {
    events.push(`${token}threw`);
    throw error;
  } finally {
    counts.leftover += current.kills.length + current.execs.length;
  }
};
registerHooks({
  load(url, context, nextLoad) {
    if (!url.endsWith('/tool/process_identity.mjs')) return nextLoad(url, context);
    return {
      format: 'module',
      shortCircuit: true,
      source: `import { process_identity as real } from ${JSON.stringify(`${url}?real`)};\n`
        + `export function process_identity(...args) { return globalThis[Symbol.for('parity.stop_poll.identity')](real, ...args); }\n`,
    };
  },
});

const lines = [];
let finished;
const stopped = new Promise(resolve => {
  finished = resolve;
});
console.error = line => {
  lines.push(String(line));
  finished();
};
const failsafe = realSetTimeout(() => {
  process.stdout.write('failsafe=the stop did not finish\n');
  process.exit(3);
}, 10000);
failsafe.unref();
process.on('beforeExit', () => finished());
const stopPath = path.join(root, 'tool', 'stop_owned.mjs');
process.argv = [process.argv[0], stopPath, '--test-clock', clockModule];
await import(pathToFileURL(stopPath).href);
await stopped;
clearTimeout(failsafe);
// The stop's own exit status is printed; the runner exits 0 once it has printed every fact.
const exitCode = process.exitCode ?? 0;
process.exitCode = 0;

// Adjacent equal tokens collapse to token*count.
const runs = list => list.reduce((out, token) => {
  const last = out.at(-1);
  if (last?.token === token) last.count += 1;
  else out.push({ token, count: 1 });
  return out;
}, []).map(({ token, count }) => (count === 1 ? `${token}` : `${token}*${count}`)).join(',');
const reported = reads.at(-1);
const classify = error => {
  if (error === undefined) return 'none';
  if (error.message === 'stop deadline exhausted') return 'deadline';
  if (error.code === 'ETIMEDOUT') return 'timeout';
  if (tags.has(error)) return 'branded';
  return 'other';
};
process.stdout.write([
  `exit_code=${exitCode}`,
  `stop_lines=${lines.length}`,
  `stop_line=${lines.join(' | ')}`,
  `reported_reads=${reads.length}`,
  `reported_tag=${reported !== undefined && tags.has(reported) ? tags.get(reported) : 'none'}`,
  `reported_class=${classify(reported)}`,
  `branded_created=${branded}`,
  ...Object.entries(counts).map(([key, value]) => `${key}=${value}`),
  `steps_unused=${Math.max(0, SCRIPT.length - counts.observations)}`,
  `sleeps=${runs(sleeps)}`,
  `options=${runs(options)}`,
  `sequence=${runs(events)}`,
].join('\n') + '\n');
