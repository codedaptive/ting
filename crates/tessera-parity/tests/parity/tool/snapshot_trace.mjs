// Keep the current and most recent child separate. Only bounded structural fields may escape.
// Record the proof-probe branch to distinguish fail-closed stops; this confers no authority.
const probeOutcomes = new Set(['not-eligible', 'not-reached-deadline', 'alive', 'esrch-native', 'esrch-non-native', 'eperm', 'other']);

function policyFields(error) {
  const code = error.code ?? 'none';
  const signal = error.signal ?? 'none';
  return {
    status: Number.isSafeInteger(error.status) ? error.status : 'none',
    signal: ['none', 'SIGTERM', 'SIGKILL'].includes(signal) ? signal : 'other',
    code: ['none', 'ETIMEDOUT', 'ENOENT', 'ESRCH', 'EPERM', 'EACCES', 'ENOBUFS', 'E2BIG', 'EINTR'].includes(code) ? code : 'other',
  };
}

export function finishInvocation(trace, began, error) {
  try {
    const child = trace.current;
    // This measures the synchronous exec API interval, not CPU time or guaranteed OS child runtime.
    child.child_elapsed_ms = Math.round(performance.now() - began);
    trace.last = child;
    Object.assign(child, error === undefined
      ? { outcome: 'success', status: 0, signal: 'none', code: 'none' }
      : { outcome: error.code === 'ETIMEDOUT' ? 'timeout' : Number.isSafeInteger(error.status) ? 'exit' : 'error', ...policyFields(error) });
  } catch {
    // Bookkeeping must not mask a child exception or bypass the existing budget checks.
  }
}

export function remaining(budget) {
  try {
    return budget();
  } catch {
    return 0;
  }
}

function failureKind(error) {
  if (error.code === 'ETIMEDOUT') return 'timeout';
  if (Number.isSafeInteger(error.status)) return 'exit';
  if (/^unreadable process row for \d+$/.test(error.message)) return 'unreadable-row';
  if (error.message === 'stop deadline exhausted') return 'deadline';
  return 'generic';
}

function invocationFields(prefix, child) {
  return ['invocation', 'cap_ms', 'child_elapsed_ms', 'outcome', 'status', 'signal', 'code']
    .map(key => `${prefix}_${key}=${child?.[key] ?? 'none'}`).join(' ');
}

export function annotate(error, pid, trace, elapsed, left) {
  const kind = failureKind(error);
  const { status, signal, code } = policyFields(error);
  const observations = { 'first observation': 'first', 'second observation': 'second', 'liveness check': 'liveness' };
  // Only allowlisted ASCII facts reach stop_owned. Reserve space for its longest prefix and newline.
  error[Symbol.for('parity.stop.snapshot-diagnostic')] = (`kind=${kind} status=${status} signal=${signal} code=${code} probe=${probeOutcomes.has(trace.probe) ? trace.probe : 'other'}`
    + ` pid=${Number.isSafeInteger(pid) ? pid : 0} observation=${observations[trace.phase]} attempt=${trace.attempt}/2`
    + ` cap_ms=${trace.current?.cap_ms ?? 'none'} child_elapsed_ms=${trace.current?.child_elapsed_ms ?? 'none'} lookup_ms=${elapsed} remaining_ms=${left}`
    + ` ${invocationFields('current', trace.current)} ${invocationFields('last', trace.last)}`
    + ` last_observation=${observations[trace.last?.observation] ?? 'none'} last_attempt=${trace.last ? `${trace.last.attempt}/2` : 'none'}`
    + ' invocation_scope=exec-api interval=sync'
    + (kind === 'unreadable-row' ? ` row=unmatched ${trace.shape ?? ''}` : '')).slice(0, 1960);
}


export function recordShape(trace, text) {
  try {
    const tokens = text.match(/\S+/g) ?? [];
    trace.shape = `output=${text.length ? 'nonempty' : 'empty'} chars=${Array.from(text).length} bytes=${Buffer.byteLength(text)} lines=${text.length ? text.split('\n').length - Number(text.endsWith('\n')) : 0}`
      + ` header_five=${tokens.length >= 5} tokens=${tokens.length} numeric_tokens=${tokens.filter(token => /^\d+$/.test(token)).length}`
      + ` uid_numeric=${/^\d+$/.test(tokens[5] ?? '')} stat_uppercase=${/^[A-Z]\S*$/.test(tokens[6] ?? '')}`;
  } catch {
    // Diagnostic bookkeeping must never replace an inspection failure or change its classification.
  }
}
