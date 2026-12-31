#!/usr/bin/env node
import { readFileSync } from 'node:fs';

function broke(why) {
  process.stderr.write(`query_hit: ${why}\n`);
  process.exit(2);
}

const args = process.argv.slice(2);
if (args.length !== 2) broke('usage: query_hit.mjs <answer-file> <wanted-name>');
const [file, wanted] = args;
let text;
try {
  text = readFileSync(file, 'utf8');
} catch (error) {
  broke(error.message.split('\n')[0]);
}
const lines = text.split('\n');
const end = lines.findIndex((line) => line === '--- stderr ---' || /^--- exit -?\d+ ---$/.test(line));
let json;
try {
  json = JSON.parse(lines.slice(0, end === -1 ? lines.length : end).join('\n'));
} catch (error) {
  broke(`${file}: ${error.message.split('\n')[0]}`);
}
const hit = Array.isArray(json?.results) && json.results.some((result) => result?.node?.name === wanted);
process.exit(hit ? 0 : 1);
