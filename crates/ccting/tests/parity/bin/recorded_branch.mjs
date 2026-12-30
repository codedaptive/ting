#!/usr/bin/env node
import { readFileSync } from 'node:fs';

function broke(why) {
  process.stderr.write(`recorded_branch: ${why.split('\n')[0]}\n`);
  process.exit(2);
}

const args = process.argv.slice(2);
if (args.length !== 2) broke('usage: recorded_branch.mjs <answer-file> <branch>');
const [file, branch] = args;
let json;
try {
  const [stdout] = readFileSync(file, 'utf8').split(/^--- (?:stderr|exit -?\d+) ---$/m, 1);
  json = JSON.parse(stdout);
} catch (error) {
  broke(`${file}: ${error.message}`);
}
const layers = json?.indexState ?? [];
console.log(Array.isArray(layers) && layers.some((layer) => layer?.folder === branch && 'graph' in layer) ? 'yes' : 'no');
