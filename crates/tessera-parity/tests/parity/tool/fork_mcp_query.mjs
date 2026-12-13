#!/usr/bin/env node
// Classify a neutral query before starting the fork's stdio launcher. The caller supplies fork_env so the
// machine server belongs to this run and the existing owned stop covers it.
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { mcpArgs } from './mcp_args.mjs';

const [dir, tool, ...tokens] = process.argv.slice(2);
try {
  const mapped = mcpArgs(tool, tokens, dir);
  if (mapped.skip) {
    process.stderr.write(`fork: skipped: ${mapped.skip}\n`);
    process.exitCode = 4;
  } else {
    const result = spawnSync(process.execPath, [fileURLToPath(new URL('./mcp-call.mjs', import.meta.url)),
      dir, `codegraph_${tool}`, JSON.stringify(mapped.arguments), process.execPath,
      `${process.env.PARITY_FORK}/dist/bin/codegraph.js`], { stdio: 'inherit' });
    if (result.error) throw result.error;
    process.exitCode = result.status ?? 2;
  }
} catch (error) {
  process.stderr.write(`fork: ${error.message}\n`);
  process.exitCode = 2;
}
