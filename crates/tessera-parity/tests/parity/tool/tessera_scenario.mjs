// The Tessera adapter's scenario verbs: answers read from the state dir (jobs, open-dbs [server|builder]) and the
// refusal of any other open-dbs role. None of them starts a Tessera process. Returns null for anything else (a
// `call` included), which tool/tessera_gate.sh (through tessera_scenario_main.mjs) then hands to tool/tessera.sh
// unchanged.
import { readFileSync } from 'node:fs';
import { spawnSync } from 'node:child_process';

const done = (stdout) => ({ code: 0, stdout, stderr: '' });

function read(path) {
  try {
    return readFileSync(path, 'utf8');
  } catch {
    return null;
  }
}

// builder.log job lines (crates/builder/src/builder/format_job_line.rs) without the stamp and the `job ` word,
// in file order, as fork.sh's sed prints them.
function jobs() {
  const log = read(`${process.env.PARITY_STATE}/builder.log`) ?? '';
  const lines = log.split('\n').flatMap((line) => {
    const match = /^\S+ job ((?:start|end) .*)$/.exec(line);
    return match ? [match[1]] : [];
  });
  return done(lines.map((line) => `${line}\n`).join(''));
}

// The pid in <state>/<role>.pid; builder.pid's JSON also carries serverPid and startTime, which are not read.
function pidOf(role) {
  try {
    const pid = JSON.parse(read(`${process.env.PARITY_STATE}/${role}.pid`)).pid;
    return Number.isSafeInteger(pid) && pid > 0 ? pid : null;
  } catch {
    return null;
  }
}

// The index db paths (ccting.db) the server or the builder process holds open, from `lsof -Fn` name fields (fork.sh
// does the same). A role other than those two is a usage error (exit 2), answered here so it never reaches tessera.sh.
function openDbs(role = 'server') {
  if (role !== 'server' && role !== 'builder') {
    return { code: 2, stdout: '', stderr: 'tessera: open-dbs takes server or builder\n' };
  }
  const pid = pidOf(role);
  if (pid === null) return done('');
  const listed = spawnSync('lsof', ['-p', String(pid), '-Fn'], { encoding: 'utf8' }).stdout ?? '';
  const paths = listed
    .split('\n')
    .filter((line) => line.startsWith('n') && line.endsWith('/ccting.db'));
  return done([...new Set(paths.map((line) => line.slice(1)))].sort().map((path) => `${path}\n`).join(''));
}

export function tesseraScenario([verb, ...args]) {
  switch (verb) {
    case 'jobs':
      return jobs();
    case 'open-dbs':
      return openDbs(args[0]);
    default:
      return null;
  }
}
