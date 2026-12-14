import os from 'node:os';

// A read can consume logical time or fail. Signals change the table independently of reads.
export function processTable(entries, read = () => ({})) {
  const live = new Map(entries);
  const signals = [];
  const lookups = [];
  let elapsed = 0;
  const sleep = ms => { elapsed += ms; };
  const now = () => elapsed;

  function kill(pid, signal) {
    const entry = live.get(pid);
    if (!entry) throw Object.assign(new Error('absent'), {
      code: 'ESRCH', syscall: 'kill', errno: -os.constants.errno.ESRCH,
    });
    if (signal === 0) return true;
    signals.push([pid, signal]);
    if (signal !== 'SIGTERM' || !entry.ignoreTerm) live.delete(pid);
    return true;
  }

  function ps(pid, cap) {
    const entry = live.get(pid);
    const step = read(pid, lookups.length + 1, signals, entry);
    const lookup = { pid, cap, outcome: 'success' };
    lookups.push(lookup);
    sleep(Math.min(step.delay ?? 0, cap));
    if (step.delay >= cap) {
      lookup.outcome = 'timeout';
      throw Object.assign(new Error('timeout'), { code: 'ETIMEDOUT', signal: 'SIGKILL', status: null });
    }
    if (!entry || step.status) {
      lookup.outcome = 'exit';
      throw Object.assign(new Error(step.stderr), { status: step.status || 1, signal: null });
    }
    return step.row ?? entry.row;
  }

  /** @type {import('../../parity-process-api/src/table.mjs').ProcessTable} */
  const table = { platform: 'darwin', ps, kill };
  return { table, live, signals, lookups, now, sleep };
}
