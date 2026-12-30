// A stand-in for the fork's CLI in the cleanup regression. `hold <role> <state> <mode>` is a long-lived process that
// publishes a complete JSON record at <state>/<role>.pid; mode `respond` exits on SIGTERM and `ignore` does not.
// The real launch shapes (`serve --mcp`, and builder/main.js without arguments) use the inherited
// CODEGRAPH_STATE_DIR too. `daemon --stop` answers success and stops nothing: a successful call proves nothing.
'use strict';
const fs = require('fs');
const path = require('path');

const [verb, ...args] = process.argv.slice(2);
if (verb === 'daemon') process.exit(0);
let [role, state, mode] = args;
if (verb === 'serve' || (verb === undefined && path.basename(__filename) === 'main.js')) {
  role = verb === 'serve' ? 'server' : 'builder';
  state = process.env.CODEGRAPH_STATE_DIR;
  mode = 'respond';
} else if (verb !== 'hold') process.exit(2);
if (mode === 'ignore') process.on('SIGTERM', () => {});
const pidFile = path.join(state, `${role}.pid`);
const tmpFile = `${pidFile}.tmp`;
const pidJson = JSON.stringify({ pid: process.pid });
// FAKE_PID_WRITE_DELAY_MS is a test-only knob: it holds the .tmp file open, truncated and empty, for that many ms
// before the write, so a test can widen the open-to-write window deterministically.
const delayMs = Number(process.env.FAKE_PID_WRITE_DELAY_MS);
if (delayMs > 0) {
  const fd = fs.openSync(tmpFile, 'w');
  Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, delayMs);
  fs.writeSync(fd, pidJson);
  fs.closeSync(fd);
} else {
  fs.writeFileSync(tmpFile, pidJson);
}
fs.renameSync(tmpFile, pidFile);
setInterval(() => {}, 1000);
