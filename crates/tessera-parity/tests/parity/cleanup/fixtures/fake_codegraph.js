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
function publish() {
  fs.writeFileSync(tmpFile, pidJson);
  fs.renameSync(tmpFile, pidFile);
}

// The publication check observes the empty staging file before it releases the write.
// EOF without a release also lets the child exit if the parent abandons the test.
if (mode === 'publish') {
  fs.writeFileSync(tmpFile, '');
  process.stdin.once('data', publish);
  process.stdout.write('ready');
} else {
  publish();
  setInterval(() => {}, 1000);
}
