// Only held lookups start this script through Node on PATH; free lookups exec /bin/ps from the wrapper.
// The wrapper reserves the invocation and hold before Node startup, so killing startup cannot repeat a transient hold.
// A 2.1 s Node timer exceeds process_snapshot.mjs's 2 s cap without leaving a sleeping child on timeout.
import fs from 'node:fs';
import { execFileSync } from 'node:child_process';

const { PS_SHIM_DIR: dir, PS_SHIM_INVOCATION: invocation, PS_SHIM_TARGET: target } = process.env;

// At most four stage lines per held invocation, including the wrapper's line; no argv, environment or process output.
function record(event, detail = '') {
  fs.appendFileSync(`${dir}/trace.log`, `${event} ${invocation}${detail}\n`);
}
record('node');
const args = process.argv.slice(2);
const at = args.indexOf('-p') + 1;

function real() {
  const argv = args.map((arg, i) => (i === at ? target : arg));
  record('ps-start');
  const began = performance.now();
  let output;
  try {
    output = execFileSync('/bin/ps', argv, { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] });
  } finally {
    record('ps-end', ` ${Math.ceil(performance.now() - began)}`);
  }
  process.stdout.write(output);
}

setTimeout(real, 2100);
