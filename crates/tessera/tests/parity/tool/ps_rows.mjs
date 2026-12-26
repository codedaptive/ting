import { execFile } from 'node:child_process';
import { promisify } from 'node:util';

const ROW = /^\s*(\d+)\s+(\d+)\s+(\d+)\s+(\d+)\s+(\S+)\s+(.*\S)\s*$/;
const ENVIRONMENT = / (?=[A-Za-z_][A-Za-z0-9_]*=)/;
const MAX_BUFFER = 64 * 1024 * 1024;

export async function ps_rows(program = process.env.PARITY_PS || 'ps', { environment = false } = {}) {
  const { stdout } = await promisify(execFile)(
    program,
    [environment ? '-Eaxww' : '-axww', '-o', 'pid=,ppid=,pgid=,rss=,etime=,command='],
    { env: { ...process.env, LC_ALL: 'C' }, maxBuffer: MAX_BUFFER },
  );
  return stdout.split('\n').flatMap((line) => {
    const row = ROW.exec(line);
    if (!row) return [];
    const [, pid, ppid, pgid, rssKb, etime, command] = row;
    const read = { pid: Number(pid), ppid: Number(ppid), pgid: Number(pgid), rssKb: Number(rssKb), etime, command };
    if (!environment) return [read];
    const [argv, ...variables] = command.split(ENVIRONMENT);
    return [{ ...read, command: argv, environment: variables.join(' ') }];
  });
}
