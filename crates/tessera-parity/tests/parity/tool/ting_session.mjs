// One Ting session of tool/many_sessions.mjs: `<bin> botlink call <tool> <json> --http` in the corpus, repeated every
// pollMs until an answer counts or the deadline passes. Bare --http reaches the machine server recorded in the state
// dir over MCP streamable HTTP, starting it when none runs, so N sessions share one server. Botlink prints the raw MCP
// result and exits 0 answered, 2 isError, 1 failure. An answer counts when the exit is 0 and its first text does not
// match `pending` (the building note a server gives while the index is not ready yet).
import { execFile } from 'node:child_process';
import { setTimeout as wait } from 'node:timers/promises';

const NAME = 'explore';
// One explore answer on a large repo is well under this; it only bounds a runaway output.
const MAX_BUFFER = 64 * 1024 * 1024;

function botlink(launch, args, cwd, timeout) {
  return new Promise((resolve) => {
    execFile(launch.program, [...launch.prefix, ...args], { cwd, env: launch.env, timeout, maxBuffer: MAX_BUFFER },
      (error, stdout, stderr) => {
        // A spawn failure or a kill has no numeric exit code; its message is all there is to keep.
        const code = error ? (typeof error.code === 'number' ? error.code : -1) : 0;
        resolve({ code, stdout, stderr: code === -1 ? `${stderr}${error.message}` : stderr });
      });
  });
}

function firstText(stdout) {
  try {
    const text = JSON.parse(stdout).content?.[0]?.text;
    return typeof text === 'string' ? text : null;
  } catch {
    return null;
  }
}

export async function ting_session(launch, { index, corpus, query, pollMs, deadlineMs, pending, runStart }) {
  const began = performance.now();
  const json = JSON.stringify({ projectPath: corpus, query });
  let attempts = 0;
  let last = '';
  let error = null;
  const result = (answered) => ({
    index,
    tool: NAME,
    answered,
    firstAnswerMs: answered ? Math.round(performance.now() - began) : null,
    answeredAtMs: answered ? Math.round(performance.now() - runStart) : null,
    attempts,
    answerHead: last.slice(0, 300),
    error,
  });
  for (;;) {
    const left = deadlineMs - (performance.now() - began);
    if (left <= 0) {
      error = `no counting answer within ${deadlineMs} ms`;
      return result(false);
    }
    attempts += 1;
    const reply = await botlink(launch, ['botlink', 'call', NAME, json, '--http'], corpus, Math.ceil(left));
    const text = firstText(reply.stdout);
    last = text ?? `${reply.stdout}${reply.stderr}`;
    if (reply.code === 0 && text !== null && !pending.test(text)) return result(true);
    // A server that does not know the tool answers the same on every call: that answer stands.
    if (reply.code === 1 && last.includes('Unknown tool')) {
      error = `${NAME} is not a known tool`;
      return result(false);
    }
    await wait(Math.min(pollMs, left));
  }
}
