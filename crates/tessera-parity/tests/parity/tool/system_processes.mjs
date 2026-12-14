// The OS process table. Each lookup has its own child and timeout.
import { execFileSync } from 'node:child_process';

const darwin = process.platform === 'darwin';

function ps(pid, cap) {
  const columns = darwin ? ['lstart', 'uid', 'stat', 'command'] : ['lstart', 'uid', 'stat'];
  const args = [darwin ? '-Eww' : '-ww', '-p', String(pid), ...columns.flatMap(column => ['-o', `${column}=`])];
  const options = {
    encoding: 'utf8',
    timeout: cap,
    killSignal: 'SIGKILL',
    stdio: ['ignore', 'pipe', 'pipe'],
    env: { ...process.env, LC_ALL: 'C', TZ: 'UTC0' },
  };
  return execFileSync('ps', args, options);
}

/** @type {import('../../../../parity-process-api/src/table.mjs').ProcessTable} */
export const systemProcesses = {
  platform: process.platform,
  ps,
  kill: (pid, signal) => process.kill(pid, signal),
};
