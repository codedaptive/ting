import path from 'node:path';
import { process_snapshot } from './process_snapshot.mjs';

function expectedCommand(args, role, fork, state) {
  const cli = path.join(fork, 'dist/bin/codegraph.js');
  const builder = path.join(fork, 'dist/extensions/host/builder/main.js');
  const entry = args.findIndex(arg => arg === cli || arg === builder);
  if (entry < 0) return null;
  const signature = args.slice(entry).join('\0');
  const fixture = ['respond', 'ignore'].map(mode => [cli, 'hold', role, state, mode].join('\0'));
  if (fixture.includes(signature)) return 'fixture';
  const real = role === 'server' ? [cli, 'serve', '--mcp'] : [builder];
  return signature === real.join('\0') ? 'fork' : null;
}

function hasEnvironment(env, key, value) {
  const values = env.filter(item => item.startsWith(`${key}=`));
  return values.length === 1 && values[0] === `${key}=${value}`;
}

function positivelyOther({ uid, args, env }, state) {
  if (uid !== process.getuid()) return true;
  if (!/^node(?:js)?$/.test(path.basename(args[0]))) return true;
  const values = env.filter(item => item.startsWith('PARITY_STATE='));
  return values.length === 1 && values[0] !== `PARITY_STATE=${state}`;
}

// A PID is only a locator. Ownership also needs the exact entry/role AND the inherited isolated
// state/home. A shared fork checkout alone cannot distinguish this run from another run.
// Forward snapshot options and unobserved results unchanged: an unmatched row cannot prove ownership.
export function process_identity(pid, role, { fork, state, home }, budget, options = {}) {
  const snapshot = process_snapshot(pid, budget, options);
  if (snapshot.kind === 'gone' || snapshot.kind === 'unobserved') return snapshot;
  const { stamp, args, env } = snapshot;
  if (positivelyOther(snapshot, state)) return { kind: 'other', stamp };
  // Darwin ps cannot distinguish spaces inside argv from separators. Refuse ambiguous paths
  // rather than guessing a process's role or accidentally matching environment text as argv.
  if ([fork, state, home].some(value => /\s/.test(value))) throw new Error('ambiguous process paths');
  if (!hasEnvironment(env, 'PARITY_STATE', state) || !hasEnvironment(env, 'PARITY_HOME', home)) {
    throw new Error(`cannot prove state/home ownership of pid ${pid}`);
  }
  const command = expectedCommand(args, role, fork, state);
  if (command === 'fixture') return { kind: 'owned', stamp };
  if (command === 'fork' && hasEnvironment(env, 'CODEGRAPH_STATE_DIR', state) && hasEnvironment(env, 'HOME', home)) {
    return { kind: 'owned', stamp };
  }
  throw new Error(`cannot prove ${role} identity of pid ${pid}`);
}
