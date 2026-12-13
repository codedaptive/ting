// Trace only the adapter's ps children; tracing must never change the child result.
if (process.env.SNAP_DIAG_TRACE) {
  const childProcess = require('node:child_process');
  const fs = require('node:fs');
  const original = childProcess.execFileSync;
  let invocation = 0;
  childProcess.execFileSync = function (file, args, options) {
    if (file !== 'ps') return original.apply(this, arguments);
    const n = ++invocation;
    const tracedOptions = { ...options, env: { ...options.env, SNAP_DIAG_INVOCATION: String(n) } };
    let error;
    try {
      return original.call(this, file, args, tracedOptions);
    } catch (caught) {
      error = caught;
      throw caught;
    } finally {
      try {
        const kind = !error ? 'success' : error.code === 'ETIMEDOUT' ? 'timeout'
          : Number.isInteger(error.status) ? 'exit' : 'error';
        fs.appendFileSync(process.env.SNAP_DIAG_TRACE,
          `invocation=${n} kind=${kind} cap_ms=${options.timeout ?? 'none'} code=${error?.code ?? 'none'} signal=${error?.signal ?? 'none'}\n`);
      } catch {
        // A failed trace write cannot replace the result or error.
      }
    }
  };
  require('node:module').syncBuiltinESMExports();
}
