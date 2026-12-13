// Ask Tessera to stop, then observe the server/builder pids under one budget. The adapter never signals those
// pids itself: an unreadable record or an unproved exit retains the run rather than authorizing cleanup.
import { lstatSync, readFileSync, constants } from 'node:fs';
import { join } from 'node:path';
import { performance } from 'node:perf_hooks';
import { setTimeout as delay } from 'node:timers/promises';
import { tesseraProcess } from './tessera_process.mjs';

export async function tesseraStop() {
  const timeoutS = Number(process.env.PARITY_STOP_TIMEOUT_S ?? 20);
  const callMs = Number(process.env.PARITY_CALL_TIMEOUT_S ?? 120) * 1000;
  if (![timeoutS, callMs].every((value) => Number.isFinite(value) && value > 0)) {
    throw new Error('stop and call bounds must be positive');
  }
  const deadline = performance.now() + timeoutS * 1000;
  let pids;
  try {
    pids = ['server.pid', 'builder.pid'].map((name) => pidOf(join(process.env.PARITY_STATE, name)))
      .filter((pid) => pid !== undefined);
  } catch (error) {
    return { code: 1, stdout: '', stderr: `tessera: stop: ${error.message}\n` };
  }
  if (pids.length === 0) return { code: 0, stdout: '', stderr: '' };
  const remaining = deadline - performance.now();
  if (remaining <= 0) return survivors(pids);
  const result = await tesseraProcess(process.cwd(), ['daemon', '--stop'], Math.min(callMs, remaining));
  if (result.timedOut) return { code: 1, stdout: '', stderr: result.stderr + survivors(pids).stderr };
  let live = pids.filter(alive);
  while (live.length && performance.now() < deadline) {
    // A short poll observes exit without spending the full stop budget when the daemon finishes promptly.
    await delay(Math.max(0, Math.min(50, deadline - performance.now())));
    live = live.filter(alive);
  }
  return survivors(live);
}

function pidOf(path) {
  let stat;
  try {
    stat = lstatSync(path);
  } catch (error) {
    if (error.code === 'ENOENT') return undefined;
    throw error;
  }
  if (!stat.isFile()) throw new Error(`${path} is not a regular pid file`);
  // O_NOFOLLOW also refuses a symlink swapped in after lstat; malformed or disappearing records fail closed.
  const record = JSON.parse(readFileSync(path, { encoding: 'utf8', flag: constants.O_RDONLY | constants.O_NOFOLLOW }));
  if (!Number.isInteger(record?.pid) || record.pid <= 0 || record.pid > 2147483647) {
    throw new Error(`${path} has no valid numeric pid`);
  }
  return record.pid;
}

function alive(pid) {
  try {
    process.kill(pid, 0);
    return true;
  } catch (error) {
    // Only ESRCH proves absence; EPERM and other observation failures remain survivors.
    return error.code !== 'ESRCH';
  }
}

function survivors(pids) {
  return { code: pids.length ? 1 : 0, stdout: '',
    stderr: pids.length ? `tessera: stop: surviving pids: ${pids.join(', ')}\n` : '' };
}
