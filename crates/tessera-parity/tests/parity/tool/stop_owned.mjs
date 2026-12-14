import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { safe_path } from '../bin/safe_path.mjs';
import { process_identity } from './process_identity.mjs';
import { systemProcesses } from './system_processes.mjs';
import { stop_budget } from './stop_budget.mjs';

// This stop runs once; keep its presentation stage separate from snapshot-local observation/retry state.
const stage = {};

function recordPid(record, state, file) {
  if (!record || !Number.isSafeInteger(record.pid) || record.pid <= 1) throw new Error(`invalid PID: ${file}`);
  if (record.stateDir !== undefined && record.stateDir !== state) throw new Error(`PID state mismatch: ${file}`);
  return record.pid;
}

function readPid(state, role) {
  const file = path.join(state, `${role}.pid`);
  const stat = safe_path(file, true);
  if (!stat) return null;
  if (!stat.isFile() || stat.nlink !== 1) throw new Error(`not a private regular PID file: ${file}`);
  const fd = fs.openSync(file, fs.constants.O_RDONLY | fs.constants.O_NOFOLLOW);
  try {
    const opened = fs.fstatSync(fd);
    if (opened.dev !== stat.dev || opened.ino !== stat.ino) throw new Error(`PID file changed: ${file}`);
    return recordPid(JSON.parse(fs.readFileSync(fd, 'utf8')), state, file);
  } finally {
    fs.closeSync(fd);
  }
}

async function terminate(target, context, budget, now, psOptions, role = target?.role) {
  if (!target || target.kind !== 'owned') return;
  stage.role = role;
  const observe = options => {
    const current = process_identity(target.pid, target.role, context, budget, { ...options, ...psOptions });
    if (current.kind === 'gone' || current.kind === 'unobserved') return current;
    if (current.kind !== 'owned' || current.stamp !== target.stamp) {
      throw new Error(`process identity changed: ${target.pid}`);
    }
    return current;
  };
  const signal = name => {
    if (observe({ postSignalOwned: false }).kind === 'gone') return false;
    budget();
    try {
      psOptions.table.kill(target.pid, name);
    } catch (error) {
      if (error.code !== 'ESRCH') throw error;
    }
    return true;
  };
  // 750 ms lets normal shutdown release handles; KILL gets another 750 ms. An unmatched row
  // proves nothing: start polls only within the window, retaining the first error of each unbroken
  // unobserved run. An owned observation clears it; the shared budget also bounds the work.
  let unobservedError;
  for (const name of ['SIGTERM', 'SIGKILL']) {
    stage.phase = `pre-${name}`;
    // Scope proof permission to this phase's actual signal attempt, not a previous phase's signal.
    const postSignalOwned = signal(name);
    unobservedError = undefined;
    stage.phase = `post-${name}`;
    const until = now() + 750;
    do {
      if (now() >= until) break;
      const current = observe(postSignalOwned === true
        ? { postSignalOwned, unobservedOnUnmatchedRow: true } : { postSignalOwned });
      if (current.kind === 'gone') return;
      unobservedError = current.kind === 'unobserved' ? unobservedError ?? current.error : undefined;
      await psOptions.sleep(Math.min(40, budget()));
    } while (now() < until);
  }
  if (unobservedError) {
    budget();
    throw unobservedError;
  }
  throw new Error(`termination unproven: ${target.role} pid ${target.pid}`);
}

// Do not invoke `daemon --stop`: an unresponsive CLI would make cleanup unbounded, and its
// exit code says nothing about the builder. Inspect the actual run identities and observe both exits.
async function stop_owned() {
  const args = process.argv.slice(2);
  if (args.length !== 0 && (args.length !== 2 || args[0] !== '--test-clock')) {
    throw new Error('stop accepts only --test-clock <module path>');
  }
  // Test clocks may also set the real ps-child cap; production uses the snapshot's default.
  const clock = args.length ? await import(pathToFileURL(path.resolve(args[1])).href) : undefined;
  const now = clock ? clock.now : () => performance.now();
  const psCapMs = clock?.ps_cap_ms;
  if (psCapMs !== undefined && (!Number.isSafeInteger(psCapMs) || psCapMs <= 0)) {
    throw new Error('invalid test ps cap');
  }
  const psOptions = {
    psCapMs,
    table: clock?.table ?? systemProcesses,
    sleep: clock?.sleep ?? (ms => new Promise(resolve => setTimeout(resolve, ms))),
  };
  const budget = args.length ? stop_budget(20000, now) : stop_budget();
  const context = {
    fork: process.env.PARITY_FORK,
    state: process.env.PARITY_STATE,
    home: process.env.PARITY_HOME,
  };
  for (const dir of [context.state, context.home]) {
    const stat = safe_path(dir, true);
    budget();
    if (stat && !stat.isDirectory()) throw new Error(`not a directory: ${dir}`);
  }
  const inspect = (role, label = role) => {
    stage.role = label;
    stage.phase = 'initial';
    budget();
    const pid = readPid(context.state, role);
    budget();
    return pid === null ? null : { pid, role, ...process_identity(pid, role, context, budget, { postSignalOwned: false, ...psOptions }) };
  };
  // Validate both records before signalling either. Stop the server first so it cannot restart
  // a builder we just killed; retain the original builder identity even if it removes its PID early.
  const server = inspect('server');
  const builder = inspect('builder');
  await terminate(server, context, budget, now, psOptions);
  const finalBuilder = inspect('builder', 'final-builder');
  await terminate(builder, context, budget, now, psOptions);
  if (finalBuilder && finalBuilder.pid !== builder?.pid) await terminate(finalBuilder, context, budget, now, psOptions, 'final-builder');
  budget();
}

stop_owned().catch(error => {
  const location = stage.role ? `role=${stage.role} phase=${stage.phase}` : 'phase=initial';
  // Unknown errors, including filesystem and signal failures, may contain paths or environment text.
  const annotation = error[Symbol.for('parity.stop.snapshot-diagnostic')] ?? 'kind=generic';
  // All fields are ASCII structural facts; reserve one byte for console.error's terminating newline.
  console.error(`fork: stop unproven: ${location} ${annotation}`.slice(0, 2047));
  process.exitCode = 1;
});
