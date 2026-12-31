#!/usr/bin/env node
import { readFileSync, realpathSync } from 'node:fs';

function fail(why) {
  process.stderr.write(`index_state_depth: ${why}\n`);
  process.exit(1);
}

function resolved(path) {
  try {
    return realpathSync(path);
  } catch {
    return path;
  }
}

const args = process.argv.slice(2);
if (args.length < 1 || args.length > 2) {
  process.stderr.write('usage: index_state_depth.mjs <status-json-file> [<root>]\n');
  process.exit(2);
}
const [file, root] = args;
let status;
try {
  status = JSON.parse(readFileSync(file, 'utf8'));
} catch (error) {
  fail(error.message);
}
if (root !== undefined) {
  if (status?.initialized !== true) fail(`initialized ${status?.initialized}`);
  if (resolved(status?.projectPath) !== resolved(root)) fail(`projectPath ${status?.projectPath}`);
}
if (!Array.isArray(status?.indexState)) fail(`${file} has no indexState list`);
process.stdout.write(`${status.indexState.length}\n`);
