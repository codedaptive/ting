// Controlled runner for tool/stop_owned.mjs (argv: <test root> <inject call number | none> [routing scenario]). The test root holds copies of the
// real stop_owned.mjs, stop_budget.mjs and safe_path.mjs, and a modelled process_identity.mjs. Every process.kill is
// intercepted before the import and nothing is forwarded; the pids are synthetic and never inspected. The clock is real
// time plus an offset, which moves past the 750 ms grace after one post-TERM observation. The stop's own failure line goes
// to <test root>/stop_stderr.txt; stdout carries call/signal counts, routing options and structural facts.
import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';

const [root, injectArg, scenarioName] = process.argv.slice(2);
const injectAt = injectArg === 'none' ? undefined : Number(injectArg);
// Scripted routing scenarios: answers[k] is the answer to identity question k+1 (owned, gone or throw). esrchOnceTerm
// makes the first intercepted TERM throw a scripted ESRCH, exercising the attempted-signal branch.
const SCENARIOS = {
  // Pre-KILL precheck sees the server gone: no KILL is sent, yet the post-KILL observation still runs without an attempt.
  'precheck-gone-no-attempt': { answers: ['owned', 'owned', 'owned', 'owned', 'gone', 'gone', 'owned', 'owned', 'gone'] },
  // TERM and KILL both reach the intercepted process.kill; the post-KILL question fails after the KILL attempt.
  'post-kill-after-attempt': { answers: ['owned', 'owned', 'owned', 'owned', 'owned', 'throw'] },
  // Scripted ESRCH from the intercepted first TERM still counts as an attempt; its post-TERM question follows.
  'native-esrch-term': { answers: ['owned', 'owned', 'owned', 'gone', 'owned', 'owned', 'gone'], esrchOnceTerm: true },
  // Pre-TERM precheck sees the server gone: no TERM, and the post-TERM observation runs without an attempt.
  'precheck-gone-before-term': { answers: ['owned', 'owned', 'gone', 'gone', 'owned', 'owned', 'gone'] },
};
const SCENARIO = SCENARIOS[scenarioName];
let esrchUsed = false;
const PIDS = { server: 2147480001, builder: 2147480002 };
const IDENTITY = Symbol.for('parity.snapshot_assoc.identity');
const state = path.join(root, 'state');
const home = path.join(root, 'home');

for (const [role, pid] of Object.entries(PIDS)) {
  fs.writeFileSync(path.join(state, `${role}.pid`), JSON.stringify({ pid }));
}
process.env.PARITY_FORK = path.join(root, 'fork');
process.env.PARITY_STATE = state;
process.env.PARITY_HOME = home;

let offset = 0;
const realNow = performance.now.bind(performance);
Object.defineProperty(globalThis, 'performance', { configurable: true, value: { now: () => realNow() + offset } });

let identityCalls = 0;
let injected;
const optionsSeen = [];
globalThis[IDENTITY] = (_pid, role, _context, _budget, options) => {
  identityCalls += 1;
  optionsSeen.push(options?.postSignalOwned === true ? 'T' : 'F');
  if (identityCalls === 4) offset += 1000;
  if (identityCalls === injectAt) {
    injected = identityCalls;
    throw new Error(`injected identity failure ${process.env.SNAP_ASSOC_SECRET_TAIL}`);
  }
  if (SCENARIO) {
    const answer = SCENARIO.answers[identityCalls - 1];
    if (answer === 'throw') throw new Error(`injected identity failure ${process.env.SNAP_ASSOC_SECRET_TAIL}`);
    return answer === 'gone' ? { kind: 'gone' } : { kind: 'owned', stamp: `stamp-${role}` };
  }
  return { kind: 'owned', stamp: `stamp-${role}` };
};

const synthetic = new Set(Object.values(PIDS));
const signals = { SIGTERM: 0, SIGKILL: 0, other: 0 };
let outsideSynthetic = 0;
process.kill = (pid, signal) => {
  if (!synthetic.has(pid)) outsideSynthetic += 1;
  if (signal === 'SIGTERM' || signal === 'SIGKILL') signals[signal] += 1;
  else signals.other += 1;
  if (SCENARIO?.esrchOnceTerm && signal === 'SIGTERM' && !esrchUsed) {
    esrchUsed = true;
    throw Object.assign(new Error('no such process'), { code: 'ESRCH' });
  }
  return true;
};

const captured = [];
let finished;
const stopped = new Promise(resolve => {
  finished = resolve;
});
console.error = line => {
  captured.push(`${line}\n`);
  finished();
};

const failsafe = setTimeout(() => {
  process.stdout.write('failsafe=the stop did not finish\n');
  process.exit(3);
}, 10000);
// A clean stop writes no failure line: it finishes when its own timers drain, so the failsafe must not hold the loop open.
failsafe.unref();
process.on('beforeExit', () => finished());
// The imported stop gets its own empty option list, not this runner's root and scenario arguments.
process.argv = [process.argv[0], path.join(root, 'tool', 'stop_owned.mjs')];
await import(pathToFileURL(path.join(root, 'tool', 'stop_owned.mjs')).href);
await stopped;
clearTimeout(failsafe);

fs.writeFileSync(path.join(root, 'stop_stderr.txt'), captured.join(''));
process.stdout.write([
  `identity_calls=${identityCalls}`,
  `injected=${injected ?? 'none'}`,
  `signal_term=${signals.SIGTERM}`,
  `signal_kill=${signals.SIGKILL}`,
  `other_signals=${signals.other}`,
  `kill_targets_synthetic=${outsideSynthetic === 0}`,
  `stop_lines=${captured.length}`,
  `identity_options=${optionsSeen.join(',')}`,
].join('\n') + '\n');
