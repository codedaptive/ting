// One stdio MCP session of tool/many_sessions.mjs, the way an agent host keeps one: start `<launcher> serve --mcp` in
// the corpus, send initialize and notifications/initialized (as tool/mcp-call.mjs does), then tools/call
// codegraph_explore every pollMs until an answer counts or the deadline passes. An answer counts when the result is
// not isError and its first text does not match `pending`. The launcher stays alive after answering, since the
// measure is of kept-alive sessions, until close() ends its stdin, waits up to 10 s for it to exit, then kills it.
// A launcher that exits before the answer fails the session with the tail of its stderr.
import { spawn } from 'node:child_process';
import { pathToFileURL } from 'node:url';
import { setTimeout as wait } from 'node:timers/promises';

const TOOL = 'codegraph_explore';
const CLOSE_GRACE_MS = 10_000;

export function stdio_session(launch, { index, corpus, query, pollMs, deadlineMs, pending, runStart }) {
  const began = performance.now();
  const child = spawn(launch.program, [...launch.prefix, 'serve', '--mcp'], { cwd: corpus, env: launch.env });
  const waiting = new Map();
  let stderr = '';
  let buf = '';
  let nextId = 1;
  child.stdin.on('error', () => {}); // a write after the launcher died; its exit already fails the session
  child.stderr.setEncoding('utf8').on('data', (chunk) => { stderr += chunk; });
  child.stdout.setEncoding('utf8').on('data', (chunk) => {
    buf += chunk;
    for (let nl = buf.indexOf('\n'); nl !== -1; nl = buf.indexOf('\n')) {
      const line = buf.slice(0, nl).trim();
      buf = buf.slice(nl + 1);
      try {
        const msg = JSON.parse(line);
        if (typeof msg.id === 'number') waiting.get(msg.id)?.(msg);
      } catch { /* not a JSON-RPC line */ }
    }
  });
  const exited = new Promise((resolve) => {
    child.on('error', (error) => resolve(`could not start: ${error.message}`));
    child.on('exit', (code, signal) => resolve(`exited (${signal ?? code})`));
  });
  let deadlineTimer;
  const late = new Promise((resolve) => { deadlineTimer = setTimeout(resolve, deadlineMs); });

  // Resolves with the reply, or throws when the launcher exits or the deadline passes first.
  function request(method, params) {
    const id = nextId++;
    const reply = new Promise((resolve) => waiting.set(id, resolve));
    child.stdin.write(`${JSON.stringify({ jsonrpc: '2.0', id, method, params })}\n`);
    return Promise.race([
      reply,
      exited.then((how) => { throw new Error(`the launcher ${how} before it answered; stderr tail:\n${stderr.slice(-1500)}`); }),
      late.then(() => { throw new Error(`no counting answer within ${deadlineMs} ms`); }),
    ]);
  }

  let attempts = 0;
  let last = '';
  const result = (answered, error) => ({
    index,
    tool: TOOL,
    answered,
    firstAnswerMs: answered ? Math.round(performance.now() - began) : null,
    answeredAtMs: answered ? Math.round(performance.now() - runStart) : null,
    attempts,
    answerHead: last.slice(0, 300),
    error,
  });

  async function converse() {
    const init = await request('initialize', {
      protocolVersion: '2025-11-25',
      capabilities: {},
      clientInfo: { name: 'tessera-parity', version: '0.0.0' },
      rootUri: pathToFileURL(corpus).href,
    });
    if (init.error) throw new Error(`initialize failed: ${JSON.stringify(init.error)}`);
    child.stdin.write(`${JSON.stringify({ jsonrpc: '2.0', method: 'notifications/initialized' })}\n`);
    for (;;) {
      attempts += 1;
      const res = await request('tools/call', { name: TOOL, arguments: { projectPath: corpus, query } });
      const text = res.result?.content?.[0]?.text;
      last = typeof text === 'string' ? text : JSON.stringify(res.error ?? res.result);
      if (res.result && res.result.isError !== true && !pending.test(last)) return result(true, null);
      await Promise.race([wait(pollMs), late]);
    }
  }

  const answered = converse()
    .catch((error) => result(false, error.message))
    .finally(() => clearTimeout(deadlineTimer));

  async function close() {
    child.stdin.end();
    if (child.exitCode !== null || child.signalCode !== null) return;
    const graceTimer = setTimeout(() => child.kill('SIGKILL'), CLOSE_GRACE_MS);
    await exited;
    clearTimeout(graceTimer);
  }

  return { answered, close };
}
