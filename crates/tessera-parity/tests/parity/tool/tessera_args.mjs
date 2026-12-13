// Tessera serves twelve MCP tools, checkpoint and the five CLI-only rows; an unserved tool's row is skipped
// (`not served: <tool>`) before any routing.
// Every checkpoint row goes to Tessera's CLI `checkpoint` command (its --fresh syncs in process).
// The CLI-only rows (cli-explore, context, affected, implementations, cycles) have no MCP tool: each goes to the
// Tessera CLI command cli_only.tsv names (cliOnly), compared CLI to CLI; the comparer reads the same file.
// A `-j` row of a tool Tessera's CLI also answers with -j goes to that CLI command, so the fork's CLI golden is
// compared CLI to CLI; every other row maps to MCP through the shared fork mapping (grep --json stays MCP), and a
// `--fresh` row is sent as `fresh: true`.
import { readFileSync } from 'node:fs';
import { mcpArgs } from './mcp_args.mjs';

const served = new Set([
  'status', 'files', 'search', 'callers', 'callees', 'impact', 'node', 'explore', 'grep', 'blast', 'orphans', 'suspects',
  'checkpoint', 'cli-explore', 'context', 'affected', 'implementations', 'cycles',
]);

// CLI-only tool -> Tessera CLI command, from ../cli_only.tsv (tab-separated; blank and '#' lines skipped);
// cli-explore is named apart from the MCP explore rows.
const cliOnly = new Map(
  readFileSync(new URL('../cli_only.tsv', import.meta.url), 'utf8')
    .split('\n')
    .filter((line) => line.trim() !== '' && !line.trimStart().startsWith('#'))
    .map((line) => line.split('\t')),
);

// Tool -> Tessera CLI command for `-j` rows; status -j goes to `status -j`, status text stays MCP.
const jsonCli = new Map([['search', 'query'], ['callers', 'callers'], ['impact', 'impact'], ['files', 'files'], ['status', 'status']]);

// The Tessera CLI call for a CLI-only row; undefined for any other tool.
export function cliOnlyRoute(tool, tokens) {
  if (!cliOnly.has(tool)) return undefined;
  return { cli: [cliOnly.get(tool), ...tokens] };
}

export function tesseraArgs(tool, tokens, projectPath) {
  if (!served.has(tool)) return { skip: `not served: ${tool}` };
  if (tool === 'checkpoint') return { cli: ['checkpoint', ...tokens] };
  const route = cliOnlyRoute(tool, tokens);
  if (route) return route;
  if (tokens.includes('-j') && jsonCli.has(tool)) return { cli: [jsonCli.get(tool), ...tokens] };
  return mcpArgs(tool, tokens, projectPath);
}
