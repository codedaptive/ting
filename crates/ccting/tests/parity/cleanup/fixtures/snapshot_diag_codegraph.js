// A stand-in fork CLI for the stop-diagnostics tests. `hold <role> <state> <mode>` writes <state>/<role>.pid as the fork's
// server and builder do. On SIGTERM it first writes <state>/<role>.term, so a test can tell that a signal was sent.
// Mode `respond` exits after that; mode `ignore` keeps running.
'use strict';
const fs = require('fs');
const path = require('path');

const [verb, role, state, mode] = process.argv.slice(2);
if (verb !== 'hold') process.exit(2);
process.on('SIGTERM', () => {
  fs.writeFileSync(path.join(state, `${role}.term`), '');
  if (mode === 'respond') process.exit(0);
});
fs.writeFileSync(path.join(state, `${role}.pid`), JSON.stringify({ pid: process.pid }));
setInterval(() => {}, 1000);
