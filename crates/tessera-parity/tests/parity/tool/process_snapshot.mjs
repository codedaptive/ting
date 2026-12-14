import { observe } from './process_row.mjs';
import os from 'node:os';
import { systemProcesses } from './system_processes.mjs';
import { finishInvocation, recordShape, annotate, remaining } from './snapshot_trace.mjs';
import { stop_budget } from './stop_budget.mjs';

// Keep row-retry eligibility private: neither diagnostics nor child-error fields can confer it.
const unmatchedRowErrors = new WeakSet();
function alive(pid, table) {
  try {
    table.kill(pid, 0);
    return true;
  } catch (error) {
    if (error.code === 'ESRCH') return false;
    throw error;
  }
}

function beginObservation(trace, phase) {
  trace.phase = phase;
  trace.current = undefined;
  trace.shape = undefined;
}

function ps(pid, budget, trace) {
  const cap = budget(trace.psCapMs);
  const began = performance.now();
  // An invocation ID marks entry to execFileSync, not proof that the OS spawned a child.
  trace.current = {
    invocation: (trace.last?.invocation ?? 0) + 1, observation: trace.phase, attempt: trace.attempt,
    cap_ms: cap, outcome: 'error',
  };
  let text;
  try {
    text = trace.table.ps(pid, cap);
  } catch (error) {
    finishInvocation(trace, began, error);
    throw error;
  }
  finishInvocation(trace, began);
  budget();
  recordShape(trace, text);
  return text.trim();
}

function consistent(previous, current, pid) {
  if (previous !== undefined && previous !== current) throw new Error(`inconsistent process identity: ${pid}`);
  return current;
}

// Returning a live identity needs two complete observations agreeing on birth, uid, command and environment.
// Evidence retained across attempts vetoes identity changes; it never substitutes for the retry's fresh pair.
function inspect(pid, budget, evidence, trace) {
  let seen;
  for (const phase of ['first observation', 'second observation']) {
    beginObservation(trace, phase);
    seen = observe(pid, ps(pid, budget, trace), trace.table.platform, unmatchedRowErrors);
    evidence.stamp = consistent(evidence.stamp, seen.stamp, pid);
    if (seen.zombie) return { kind: 'gone' };
    evidence.command = consistent(evidence.command, JSON.stringify(seen.details), pid);
  }
  budget();
  if (!seen.details.args.length) throw new Error(`empty command for ${pid}`);
  return { kind: 'live', stamp: seen.stamp, uid: seen.uid, ...seen.details };
}

// Require Node's native kill error shape rather than an ESRCH code alone.
// Checks shape, not provenance: an in-process replacement of process.kill could forge every field.
function nativeKillAbsence(error) {
  return error instanceof Error && error.code === 'ESRCH'
    && error.syscall === 'kill' && error.errno === -os.constants.errno.ESRCH;
}

function resolveFailure(pid, budget, error, attempt, postSignalOwned, trace) {
  if ((error.status === 1 || error.code === 'ENOENT' || error.code === 'ESRCH') && !alive(pid, trace.table)) {
    return { kind: 'gone' };
  }
  if (attempt !== 2 || postSignalOwned !== true || !unmatchedRowErrors.has(error)) throw error;
  // An unmatched row proves nothing. After a signal attempt, accept only the probe's native-shaped ESRCH
  // as independent absence evidence; neither an unknown probe result nor a late result qualifies.
  trace.probe = 'not-reached-deadline';
  budget();
  let absent = false;
  try {
    trace.table.kill(pid, 0);
    trace.probe = 'alive';
  } catch (probeError) {
    absent = nativeKillAbsence(probeError);
    try {
      trace.probe = absent ? 'esrch-native' : probeError?.code === 'ESRCH' ? 'esrch-non-native'
        : probeError?.code === 'EPERM' ? 'eperm' : 'other';
    } catch {
      trace.probe = 'other';
    }
  }
  budget();
  if (absent) return { kind: 'gone' };
  throw error;
}

// Timeouts and nonempty unmatched rows share one entirely fresh retry; partial evidence can only
// reject an inconsistency, never supply the returned identity.
function attempts(pid, budget, trace, postSignalOwned) {
  const evidence = {};
  for (trace.attempt = 1; trace.attempt <= 2; trace.attempt++) {
    beginObservation(trace, 'liveness check');
    budget();
    if (!alive(pid, trace.table)) return { kind: 'gone' };
    try {
      return inspect(pid, budget, evidence, trace);
    } catch (error) {
      budget();
      if ((error.code === 'ETIMEDOUT' || unmatchedRowErrors.has(error)) && trace.attempt === 1) continue;
      return resolveFailure(pid, budget, error, trace.attempt, postSignalOwned, trace);
    }
  }
}

// Attach an allowlisted diagnostic when possible; the default still throws the original error.
// Opted-in post-signal callers get an unobserved result for a final branded row, not proof of exit.
export function process_snapshot(pid, budget = stop_budget(), { postSignalOwned = false, unobservedOnUnmatchedRow = false, psCapMs = 2000, table = systemProcesses } = {}) {
  const trace = { table, began: performance.now(), probe: 'not-eligible', psCapMs };
  try {
    return attempts(pid, budget, trace, postSignalOwned);
  } catch (error) {
    try {
      const elapsed = Math.round(performance.now() - trace.began);
      annotate(error, pid, trace, elapsed, remaining(budget));
    } catch {
      // Refused annotations or other diagnostic failures must retain the original error and policy fields.
    }
    if (unobservedOnUnmatchedRow === true && postSignalOwned === true && unmatchedRowErrors.has(error)) {
      budget();
      return { kind: 'unobserved', error };
    }
    throw error;
  }
}
