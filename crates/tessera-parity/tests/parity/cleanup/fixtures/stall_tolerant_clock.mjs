// A test clock for `tool/fork.sh stop --test-clock <this file>`. It follows performance.now() but counts at most
// 250 ms for any single jump between readings, limiting how much a SIGSTOP stall charges to the 20 s budget.
// Shorter intervals count in full; longer ones are clipped. The ps child timeouts and poll timers use real time.
const MAX_STEP_MS = 250;

let real = performance.now();
let elapsed = real;

export function now() {
  const reading = performance.now();
  elapsed += Math.min(reading - real, MAX_STEP_MS);
  real = reading;
  return elapsed;
}
