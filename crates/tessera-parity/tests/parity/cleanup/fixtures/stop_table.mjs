// Loaded through the adapter's clock option. Every target is synthetic.
import { processTable } from './table.mjs';

const { PARITY_FORK: fork, PARITY_STATE: state, PARITY_HOME: home } = process.env;
const options = JSON.parse(process.env.TABLE_OPTIONS);
const entries = [];
for (const [role, pid] of [['server', 101], ['builder', 102]]) {
  const mode = options[role] ?? 'respond';
  if (mode === 'gone') continue;
  const dir = mode === 'foreign' ? state + '-other' : state;
  const cli = fork + '/dist/bin/codegraph.js';
  let command = `node ${cli} hold ${role} ${mode === 'unknown' ? dir + '-other' : dir} ${mode === 'ignore' ? 'ignore' : 'respond'}`;
  if (mode === 'real') command = role === 'server' ? `node ${cli} serve --mcp` : `node ${fork}/dist/extensions/host/builder/main.js`;
  if (mode === 'unrelated') command = 'sleep 300';
  const row = `Mon Nov 3 10:00:00 2026 ${process.getuid()} S ${command} PARITY_STATE=${dir} PARITY_HOME=${home} CODEGRAPH_STATE_DIR=${dir} HOME=${home}\n`;
  entries.push([pid, { row, ignoreTerm: mode === 'ignore' }]);
}

const model = processTable(entries, (pid, n, signals, entry) => {
  if (options.timeout === n || options.timeout === 'always') return { delay: Infinity };
  if (options.swap && n >= 3) return { row: entry.row.replace('10:00:00', '10:00:01') };
  if (options.failPid && options.failPid !== pid) return {};
  if (options.afterTerm && !signals.length) return {};
  return options;
});
export const { table, now, sleep } = model;
export const ps_cap_ms = options.cap;
process.on('exit', () => {
  const { signals, lookups, live } = model;
  console.log(JSON.stringify({ signals, lookups, live: [...live.keys()], elapsed: now() }));
});
