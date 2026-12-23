#!/usr/bin/env node
import { readFileSync } from 'node:fs';

function fail(why) {
  process.stderr.write(`index_state_depth: ${why}\n`);
  process.exit(1);
}

const args = process.argv.slice(2);
if (args.length !== 1) {
  process.stderr.write('usage: index_state_depth.mjs <status-json-file>\n');
  process.exit(2);
}
let status;
try {
  status = JSON.parse(readFileSync(args[0], 'utf8'));
} catch (error) {
  fail(error.message);
}
if (!Array.isArray(status?.indexState)) fail(`${args[0]} has no indexState list`);
process.stdout.write(`${status.indexState.length}\n`);
