// MODEL, not physical proof: a test-only stand-in for tool/process_identity.mjs, copied beside the real stop_owned.mjs.
// It hands every argument, including the post-signal option, to the stop runner's model, which records that option per
// question. snapshot_reval_process_runner.mjs checks forwarding through the real process_identity with mocked OS calls.
const IDENTITY = Symbol.for('parity.snapshot_assoc.identity');

export function process_identity(pid, role, context, budget, options) {
  return globalThis[IDENTITY](pid, role, context, budget, options);
}
