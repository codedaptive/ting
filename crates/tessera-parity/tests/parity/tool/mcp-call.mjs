#!/usr/bin/env node
// One MCP tool call, the way an agent host makes it: start `<launcher...> serve --mcp` in <dir> over stdio, send
// initialize and notifications/initialized, send one tools/call, print the answer's first text block to stdout,
// then close stdin so the launcher exits. The machine server the launcher attaches to (keyed by the state dir in the
// environment) stays up between calls: that shared server is what the scenarios observe.
//
// Usage: mcp-call.mjs <dir> <tool-name> <json-arguments> <launcher> [launcher args...]
// Exit: 0 answered, 1 answered with isError, 2 JSON-RPC error, launcher exit or timeout (stderr says which).
// Node built-ins only. The 120 s bound covers a --fresh call that waits for a sync on mootx01-ce.
import { spawn } from 'node:child_process';
import { pathToFileURL } from 'node:url';

const [dir, name, argsJson, launcher, ...launcherArgs] = process.argv.slice(2);
if (!launcher) {
  process.stderr.write('usage: mcp-call.mjs <dir> <tool-name> <json-arguments> <launcher> [args...]\n');
  process.exit(2);
}
const TIMEOUT_MS = 120_000;
const child = spawn(launcher, [...launcherArgs, 'serve', '--mcp'], { cwd: dir, stdio: ['pipe', 'pipe', 'pipe'] });
let stderr = '';
let buf = '';
const waiting = new Map();
child.stderr.on('data', (c) => { stderr += c.toString('utf8'); });
child.stdout.on('data', (c) => {
  buf += c.toString('utf8');
  for (let nl = buf.indexOf('\n'); nl !== -1; nl = buf.indexOf('\n')) {
    const line = buf.slice(0, nl).trim();
    buf = buf.slice(nl + 1);
    try {
      const msg = JSON.parse(line);
      if (typeof msg.id === 'number') waiting.get(msg.id)?.(msg);
    } catch { /* not a JSON-RPC line */ }
  }
});
child.on('exit', () => fail(`the launcher exited before it answered; stderr tail:\n${stderr.slice(-1500)}`));
const timer = setTimeout(() => fail(`no answer within ${TIMEOUT_MS} ms; stderr tail:\n${stderr.slice(-1500)}`), TIMEOUT_MS);

function fail(why) {
  process.stderr.write(`mcp-call: ${why}\n`);
  process.exit(2);
}

let nextId = 1;
function request(method, params) {
  const id = nextId++;
  return new Promise((resolve) => {
    waiting.set(id, resolve);
    child.stdin.write(JSON.stringify({ jsonrpc: '2.0', id, method, params }) + '\n');
  });
}

const init = await request('initialize', {
  protocolVersion: '2025-11-25',
  capabilities: {},
  clientInfo: { name: 'tessera-parity', version: '0.0.0' },
  rootUri: pathToFileURL(dir).href,
});
if (init.error) fail(`initialize failed: ${JSON.stringify(init.error)}`);
child.stdin.write(JSON.stringify({ jsonrpc: '2.0', method: 'notifications/initialized' }) + '\n');
const res = await request('tools/call', { name, arguments: JSON.parse(argsJson) });
clearTimeout(timer);
child.removeAllListeners('exit');
child.stdin.end();
if (res.error) {
  process.stdout.write(`rpc-error: ${JSON.stringify(res.error)}\n`);
  process.exit(2);
}
const text = res.result?.content?.[0]?.text;
process.stdout.write(typeof text === 'string' ? (text.endsWith('\n') ? text : text + '\n') : '');
process.exitCode = res.result?.isError === true ? 1 : 0;
