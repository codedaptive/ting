// What one ps row is to the side under measurement: 'node' (a per-session Node launcher), 'client' (a per-session
// native client, Ting's `botlink call`), 'server' (a daemon or server), 'builder' (an indexing builder), or null
// (the driver itself, or not this side's process at all).
// The process group decides session against server: the fork's daemon and its launchers share one argv
// (`node <fork>/dist/bin/codegraph.js serve --mcp`) and the daemon's parent is a launcher while that launcher
// lives, so neither argv nor parent separates them. Session processes stay in the driver's group; daemons and
// servers are started detached or setsid'd and lead their own group, which their children inherit.
import path from 'node:path';

export function process_kind(row, { match, driverPid, driverPgid }) {
  if (row.pid === driverPid || !match.some((part) => row.command.includes(part))) return null;
  const argv = row.command.split(/\s+/);
  if (argv[1] === 'builder' || argv.some((token) => token.endsWith('/builder/main.js'))) return 'builder';
  if (row.pgid !== driverPgid) return 'server';
  return path.basename(argv[0]) === 'node' ? 'node' : 'client';
}
