// Controlled runner for tool/process_snapshot.mjs (argv: <process_snapshot.mjs path> <case>) for the revalidation tests.
// Snapshot OS calls are mocked: each ps invocation and liveness probe returns or throws its next scripted result;
// the budget is scripted and the clock is virtual. It prints result kinds, provenance booleans, call counts, the ordered
// call sequence and the safe annotation. It never prints a row, an identity value, an argument, an environment value or
// a secret.
import os from 'node:os';
import path from 'node:path';
import { spawnSync } from 'node:child_process';
import { createRequire, syncBuiltinESMExports } from 'node:module';
import { pathToFileURL } from 'node:url';

const [snapshotPath, caseName] = process.argv.slice(2);
const SECRET = process.env.SNAP_REVAL_SECRET ?? '';
const ANNOTATION = Symbol.for('parity.stop.snapshot-diagnostic');
const DEADLINE = 'stop deadline exhausted';
const LSTART = 'Mon Nov  3 10:00:00 2026';
const SERVER = 'node /fork/dist/bin/codegraph.js hold server /fork/state respond';
const ENV = `PARITY_STATE=/fork/state PARITY_HOME=/fork/home SNAP_REVAL_TAIL=${SECRET}`;

// Darwin ps rows: lstart, uid, stat, then the command with its appended environment. The decoy rows are unmatched
// by the row grammar and carry an identity that must never reach a result.
const ROWS = {
  good: `${LSTART} 501 S ${SERVER} ${ENV}\n`,
  zombie: `${LSTART} 501 Z ${SERVER} ${ENV}\n`,
  stamp: `Mon Nov  3 10:00:01 2026 501 S ${SERVER} ${ENV}\n`,
  command: `${LSTART} 501 S node /fork/dist/bin/codegraph.js hold builder /fork/state respond ${ENV}\n`,
  env: `${LSTART} 501 S ${SERVER} PARITY_STATE=/fork/state PARITY_HOME=/other/home SNAP_REVAL_TAIL=${SECRET}\n`,
  'decoy-lower': 'Tue Nov  4 09:00:00 2026 999 s node /decoy/bin/decoy.js hold decoy /decoy/state respond PARITY_STATE=/decoy/state\n',
  'decoy-uid': 'Tue Nov  4 09:00:00 2026 root S node /decoy/bin/decoy.js hold decoy /decoy/state respond PARITY_STATE=/decoy/state\n',
  empty: '',
  blank: '   \n',
};

// The identity the good rows carry, written out here rather than parsed by the module under test.
const EXPECT = {
  stamp: 'Mon Nov 3 10:00:00 2026 501:',
  uid: 501,
  args: ['node', '/fork/dist/bin/codegraph.js', 'hold', 'server', '/fork/state', 'respond'],
  env: ['PARITY_STATE=/fork/state', 'PARITY_HOME=/fork/home', `SNAP_REVAL_TAIL=${SECRET}`],
};

// execs: one step per mocked ps invocation (a row name, timeout or exit). kills: one step per liveness probe (alive, native
// esrch, forged-esrch, one of the wrong-field ESRCH shapes, message-esrch or another errno code). exhaustAt: the 1-based budget call that starts failing.
const CASES = {
  'valid-control': { execs: ['good', 'good'], kills: ['alive'] },
  'lower-then-fresh': { execs: ['decoy-lower', 'good', 'good'], kills: ['alive', 'alive'] },
  'uid-then-fresh': { execs: ['decoy-uid', 'good', 'good'], kills: ['alive', 'alive'] },
  'lower-then-zombie': { execs: ['decoy-lower', 'zombie'], kills: ['alive', 'alive'] },
  'lower-then-absent': { execs: ['decoy-lower'], kills: ['alive', 'esrch'] },
  'persistent-lower': { execs: ['decoy-lower', 'decoy-lower'], kills: ['alive', 'alive'] },
  'timeout-then-lower': { execs: ['timeout', 'decoy-lower'], kills: ['alive', 'alive'] },
  'lower-then-timeout': { execs: ['decoy-lower', 'timeout'], kills: ['alive', 'alive'] },
  'good-then-lower-then-stamp': { execs: ['good', 'decoy-lower', 'stamp'], kills: ['alive', 'alive'] },
  'good-then-lower-then-command': { execs: ['good', 'decoy-lower', 'command'], kills: ['alive', 'alive'] },
  'good-then-lower-then-env': { execs: ['good', 'decoy-lower', 'env'], kills: ['alive', 'alive'] },
  'good-then-lower-then-fresh': { execs: ['good', 'decoy-lower', 'good', 'good'], kills: ['alive', 'alive'] },
  empty: { execs: ['empty'], kills: ['alive'] },
  blank: { execs: ['blank'], kills: ['alive'] },
  'exit-once': { execs: ['exit'], kills: ['alive', 'alive'] },
  'lower-budget-at-catch': { execs: ['decoy-lower'], kills: ['alive'], exhaustAt: 4 },
  'lower-budget-before-retry': { execs: ['decoy-lower'], kills: ['alive'], exhaustAt: 5 },
  'lower-then-eperm': { execs: ['decoy-lower'], kills: ['alive', 'eperm'] },
  'eperm-first': { execs: [], kills: ['eperm'] },
};

// These cases pass an explicit post-signal option to process_snapshot, modelling the context supplied by stop_owned
// after a TERM/KILL attempt. CASES omit the option; IDENTITY_CASES below check forwarding separately.
// kills: the two attempts' liveness checks (alive), then the one post-signal probe. Budget calls 1-8 are the persistent-lower
// sequence up to the final row's catch; call 9 precedes the probe, call 10 follows it, and call 11 is the retained failure's annotation.
const POST_SIGNAL_CASES = {
  'post-absent-esrch': { execs: ['decoy-lower', 'decoy-lower'], kills: ['alive', 'alive', 'esrch'] },
  'post-probe-alive': { execs: ['decoy-lower', 'decoy-lower'], kills: ['alive', 'alive', 'alive'] },
  'post-probe-eperm': { execs: ['decoy-lower', 'decoy-lower'], kills: ['alive', 'alive', 'eperm'] },
  'post-probe-eacces': { execs: ['decoy-lower', 'decoy-lower'], kills: ['alive', 'alive', 'eacces'] },
  'post-probe-unknown': { execs: ['decoy-lower', 'decoy-lower'], kills: ['alive', 'alive', 'unknown'] },
  'post-probe-message-only': { execs: ['decoy-lower', 'decoy-lower'], kills: ['alive', 'alive', 'message-esrch'] },
  'post-probe-forged-esrch': { execs: ['decoy-lower', 'decoy-lower'], kills: ['alive', 'alive', 'forged-esrch'] },
  'post-probe-forged-esrch-wrong-syscall': { execs: ['decoy-lower', 'decoy-lower'], kills: ['alive', 'alive', 'forged-esrch-wrong-syscall'] },
  'post-probe-forged-esrch-wrong-errno': { execs: ['decoy-lower', 'decoy-lower'], kills: ['alive', 'alive', 'forged-esrch-wrong-errno'] },
  'post-probe-forged-esrch-not-error': { execs: ['decoy-lower', 'decoy-lower'], kills: ['alive', 'alive', 'forged-esrch-not-error'] },
  'post-deadline-before-probe': { execs: ['decoy-lower', 'decoy-lower'], kills: ['alive', 'alive', 'esrch'], exhaustAt: 9 },
  'post-deadline-after-probe': { execs: ['decoy-lower', 'decoy-lower'], kills: ['alive', 'alive', 'esrch'], exhaustAt: 10 },
  'post-mixed-timeout-then-row': { execs: ['timeout', 'decoy-lower'], kills: ['alive', 'alive', 'esrch'] },
  'post-mixed-row-then-timeout': { execs: ['decoy-lower', 'timeout'], kills: ['alive', 'alive', 'esrch'] },
  'post-exit-final': { execs: ['decoy-lower', 'exit'], kills: ['alive', 'alive', 'alive'] },
  'post-empty-final': { execs: ['decoy-lower', 'empty'], kills: ['alive', 'alive', 'esrch'] },
  'post-forged-error': { execs: ['forged'], kills: ['alive', 'alive', 'esrch'] },
  'post-stamp-inconsistent': { execs: ['good', 'decoy-lower', 'stamp'], kills: ['alive', 'alive', 'esrch'] },
  'post-fresh-pair-no-probe': { execs: ['good', 'decoy-lower', 'good', 'good'], kills: ['alive', 'alive', 'esrch'] },
  'post-initial-pass-false': { execs: ['decoy-lower', 'decoy-lower'], kills: ['alive', 'alive', 'esrch'], postSignal: false },
};
// identity cases enter through the real process_identity, which must forward the post-signal option unchanged.
const IDENTITY_CASES = {
  'identity-post-absent': { execs: ['decoy-lower', 'decoy-lower'], kills: ['alive', 'alive', 'esrch'], postSignal: true },
  'identity-default': { execs: ['decoy-lower', 'decoy-lower'], kills: ['alive', 'alive'] },
};
const IDENTITY_CASE = caseName in IDENTITY_CASES;
const POST_SIGNAL = caseName in POST_SIGNAL_CASES;
const CASE = IDENTITY_CASE ? IDENTITY_CASES[caseName] : POST_SIGNAL ? POST_SIGNAL_CASES[caseName] : CASES[caseName];
if (!CASE) {
  process.stderr.write('unknown case\n');
  process.exit(2);
}

let now = 0;
Object.defineProperty(globalThis, 'performance', { configurable: true, value: { now: () => now } });

const labels = new Map();
const named = (label, value) => {
  labels.set(value, label);
  return value;
};
const label = value => labels.get(value) ?? 'other';

// The esrch step throws the error Node's own process.kill raises for a reaped pid, captured before process.kill is
// replaced, so absence checks see the native code, syscall and errno rather than a fabricated copy.
function nativeEsrch() {
  const child = spawnSync('/usr/bin/true');
  try {
    process.kill(child.pid, 0);
  } catch (error) {
    if (error?.code === 'ESRCH' && error.syscall === 'kill') return error;
  }
  process.stderr.write('could not capture a native ESRCH from process.kill\n');
  process.exit(2);
}
const NATIVE_ESRCH = nativeEsrch();
const ESRCH_ERRNO = -os.constants.errno.ESRCH;

// ESRCH shapes with a wrong syscall, a wrong errno, or native fields on a non-Error object.
const WRONG_FIELD_ESRCH = {
  'forged-esrch-wrong-syscall': () => Object.assign(new Error('kill ESRCH'), { code: 'ESRCH', errno: ESRCH_ERRNO, syscall: 'open' }),
  // -1 is EPERM's negative errno, not ESRCH's.
  'forged-esrch-wrong-errno': () => Object.assign(new Error('kill ESRCH'), { code: 'ESRCH', errno: -1, syscall: 'kill' }),
  'forged-esrch-not-error': () => ({ message: 'kill ESRCH', code: 'ESRCH', errno: ESRCH_ERRNO, syscall: 'kill' }),
};
const exhausted = named('E', new Error(DEADLINE));

const execs = [...CASE.execs];
const kills = [...CASE.kills];
const events = [];
let budgetCalls = 0;
let execCalls = 0;
let aliveCalls = 0;
let nonzeroSignals = 0;

function childError(n, kind) {
  const cause = named(`C${n}`, { reason: 'child cause' });
  const error = named(`X${n}`, new Error(`ps child failed: ${SECRET}`, { cause }));
  if (kind === 'timeout') Object.assign(error, { code: 'ETIMEDOUT', signal: 'SIGKILL', status: null });
  else Object.assign(error, { status: 1, signal: null });
  return error;
}

function exec(_file, _args, options) {
  execCalls += 1;
  const step = execs.shift();
  if (step === undefined) {
    events.push(`X:unplanned:${options.timeout}`);
    throw new Error('unplanned ps invocation');
  }
  if (step === 'forged') {
    events.push('X:forged:2000');
    now += 5;
    throw named('F', Object.assign(new Error('unreadable process row for 1'), { status: 1, signal: null }));
  }
  if (step === 'timeout' || step === 'exit') {
    events.push(`X:${step === 'timeout' ? 'timeout' : 'exit1'}:${options.timeout}`);
    now += step === 'timeout' ? 2000 : 5;
    throw childError(execCalls, step);
  }
  events.push(`X:success:${options.timeout}`);
  now += 7;
  return ROWS[step];
}

function budget(cap) {
  budgetCalls += 1;
  const name = cap === undefined ? 'B' : `B${cap}`;
  if (CASE.exhaustAt !== undefined && budgetCalls >= CASE.exhaustAt) {
    events.push(`${name}!E`);
    throw exhausted;
  }
  events.push(name);
  return Math.min(cap ?? 20000, 20000);
}

function probe(signal) {
  aliveCalls += 1;
  if (signal !== 0) {
    nonzeroSignals += 1;
    events.push(`S${signal}`);
    return true;
  }
  const step = kills.shift();
  if (step === undefined) {
    events.push('K!unplanned');
    throw new Error('unplanned liveness probe');
  }
  if (step === 'alive') {
    events.push('K');
    return true;
  }
  if (step === 'message-esrch') {
    events.push('K!MESSAGE');
    throw named('P', new Error('ESRCH'));
  }
  if (step === 'forged-esrch') {
    events.push('K!FORGED');
    throw named('P', Object.assign(new Error('kill ESRCH'), { code: 'ESRCH' }));
  }
  if (step in WRONG_FIELD_ESRCH) {
    events.push(`K!${step.slice('forged-esrch-'.length).toUpperCase()}`);
    throw named('P', WRONG_FIELD_ESRCH[step]());
  }
  if (step === 'esrch') {
    events.push('K!ESRCH');
    throw named('P', NATIVE_ESRCH);
  }
  events.push(`K!${step.toUpperCase()}`);
  throw named('P', Object.assign(new Error('liveness probe failed'), { code: step.toUpperCase() }));
}
process.kill = (_pid, signal) => probe(signal);

const require = createRequire(import.meta.url);
require('node:child_process').execFileSync = exec;
syncBuiltinESMExports();

const { process_snapshot } = await import(pathToFileURL(snapshotPath).href);
// Real-module forwarding with mocked OS calls, not physical absence proof: identity must pass the options to snapshot.
const { process_identity } = IDENTITY_CASE ? await import(pathToFileURL(path.join(path.dirname(snapshotPath), 'process_identity.mjs')).href) : {};
const IDENTITY_CONTEXT = { fork: '/fork', state: '/fork/state', home: '/fork/home' };
let result;
let thrown;
try {
  if (IDENTITY_CASE) {
    result = CASE.postSignal === undefined
      ? process_identity(process.pid, 'server', IDENTITY_CONTEXT, budget)
      : process_identity(process.pid, 'server', IDENTITY_CONTEXT, budget, { postSignalOwned: CASE.postSignal });
  } else {
    result = POST_SIGNAL
      ? process_snapshot(process.pid, budget, { postSignalOwned: CASE.postSignal ?? true })
      : process_snapshot(process.pid, budget);
  }
} catch (error) {
  thrown = error;
}

const same = (a, b) => JSON.stringify(a) === JSON.stringify(b);
const fresh = {
  stamp: result?.stamp === EXPECT.stamp,
  uid: result?.uid === EXPECT.uid,
  args: same(result?.args, EXPECT.args),
  env: same(result?.env, EXPECT.env),
};

process.stdout.write([
  `result=${thrown === undefined ? (result?.kind ?? 'none') : 'threw'}`,
  `thrown=${thrown === undefined ? 'none' : label(thrown)}`,
  `thrown_cause=${thrown?.cause === undefined ? 'none' : label(thrown.cause)}`,
  `thrown_shape=${thrown === undefined ? 'none' : label(thrown) !== 'other' ? label(thrown) : /^unreadable process row for \d+$/.test(thrown.message) ? 'unreadable-row' : 'other'}`,
  `annotation=${thrown?.[ANNOTATION] ?? 'none'}`,
  ...Object.entries(fresh).map(([key, ok]) => `${key}_from_fresh=${result?.kind === 'live' ? ok : 'none'}`),
  `budget_calls=${budgetCalls}`,
  `exec_calls=${execCalls}`,
  `alive_calls=${aliveCalls}`,
  `nonzero_signals=${nonzeroSignals}`,
  `sequence=${events.join(',')}`,
].join('\n') + '\n');
