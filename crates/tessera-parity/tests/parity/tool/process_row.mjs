import fs from 'node:fs';

// One ps row: lstart (five words in the C locale), uid, stat, then on Darwin the command with its
// appended environment, kept whole so the fixed prefix never splits or exposes the tail.
const ROW = /^\s*((?:\S+\s+){4}\S+)\s+(\d+)\s+([A-Z]\S*)(?:\s+([\s\S]*))?$/;

function command(pid, tail, platform) {
  if (platform === 'linux') {
    return {
      args: fs.readFileSync(`/proc/${pid}/cmdline`, 'utf8').split('\0').filter(Boolean),
      env: fs.readFileSync(`/proc/${pid}/environ`, 'utf8').split('\0').filter(Boolean),
    };
  }
  if (platform !== 'darwin') throw new Error(`unsupported process inspection: ${platform}`);
  // ps appends the environment after argv. Expected long-lived commands have no KEY=value
  // positional arguments; ambiguous whitespace in resource paths is rejected by the identity check.
  const boundary = tail.search(/ [A-Za-z_][A-Za-z0-9_]*=/);
  return {
    args: (boundary < 0 ? tail : tail.slice(0, boundary)).split(/\s+/).filter(Boolean),
    env: boundary < 0 ? [] : tail.slice(boundary + 1).split(/\s(?=[A-Za-z_][A-Za-z0-9_]*=)/),
  };
}

// Darwin gets birth, uid, state and command from one ps run. Linux adds /proc birth ticks and
// command/environment reads; paired observations must agree before an identity can be returned.
export function observe(pid, text, platform, unmatchedRowErrors) {
  const row = ROW.exec(text);
  if (!row) {
    const error = new Error(`unreadable process row for ${pid}`);
    if (text.length > 0) unmatchedRowErrors.add(error);
    throw error;
  }
  const birth = platform === 'linux'
    ? fs.readFileSync(`/proc/${pid}/stat`, 'utf8').split(') ').pop().split(' ')[19]
    : '';
  const zombie = row[3].startsWith('Z');
  return {
    stamp: `${row[1].split(/\s+/).join(' ')} ${row[2]}:${birth}`,
    uid: Number(row[2]),
    zombie,
    details: zombie ? null : command(pid, row[4] ?? '', platform),
  };
}
