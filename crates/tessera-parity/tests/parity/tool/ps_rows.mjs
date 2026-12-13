// Every process on the machine as one row each: pid, parent, process group, resident memory, elapsed time and the
// full command line, read from one `ps` run. The process group is read because it is what tells a detached daemon
// (leader of its own group) from a session process (in the driver's group); see process_kind.mjs.
// PARITY_PS names another program in place of `ps`, so tests can supply fixed rows.
import { execFile } from 'node:child_process';
import { promisify } from 'node:util';

// pid ppid pgid rss etime command...; the command is the rest of the line.
const ROW = /^\s*(\d+)\s+(\d+)\s+(\d+)\s+(\d+)\s+(\S+)\s+(.*\S)\s*$/;
// 80 sessions with full command lines run to a few hundred KB; leave ample room.
const MAX_BUFFER = 64 * 1024 * 1024;

export async function ps_rows(program = process.env.PARITY_PS || 'ps') {
  const { stdout } = await promisify(execFile)(
    program,
    ['-axww', '-o', 'pid=,ppid=,pgid=,rss=,etime=,command='],
    { env: { ...process.env, LC_ALL: 'C' }, maxBuffer: MAX_BUFFER },
  );
  return stdout.split('\n').flatMap((line) => {
    const row = ROW.exec(line);
    if (!row) return [];
    const [, pid, ppid, pgid, rssKb, etime, command] = row;
    return [{ pid: Number(pid), ppid: Number(ppid), pgid: Number(pgid), rssKb: Number(rssKb), etime, command }];
  });
}
