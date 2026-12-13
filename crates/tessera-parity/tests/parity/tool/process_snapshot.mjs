import fs from 'node:fs';
import os from 'node:os';
import { execFileSync } from 'node:child_process';
import { stop_budget } from './stop_budget.mjs';

const darwin = process.platform === 'darwin';
// One ps row: lstart (five words in the C locale), uid, stat, then on Darwin the command with its
// appended environment, kept whole so the fixed prefix never splits or exposes the tail.
const ROW = /^\s*((?:\S+\s+){4}\S+)\s+(\d+)\s+([A-Z]\S*)(?:\s+([\s\S]*))?$/;
// Keep row-retry eligibility private: neither diagnostics nor child-error fields can confer it.
const unmatchedRowErrors = new WeakSet();
// Record the proof-probe branch to distinguish fail-closed stops; this confers no authority.
const probeOutcomes = new Set(['not-eligible', 'not-reached-deadline', 'alive', 'esrch-native', 'esrch-non-native', 'eperm', 'other']);

function alive(pid) {
  try {
    process.kill(pid, 0);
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

function policyFields(error) {
  const code = error.code ?? 'none';
  const signal = error.signal ?? 'none';
  return {
    status: Number.isSafeInteger(error.status) ? error.status : 'none',
    signal: ['none', 'SIGTERM', 'SIGKILL'].includes(signal) ? signal : 'other',
    code: ['none', 'ETIMEDOUT', 'ENOENT', 'ESRCH', 'EPERM', 'EACCES', 'ENOBUFS', 'E2BIG', 'EINTR'].includes(code) ? code : 'other',
  };
}

function finishInvocation(trace, began, error) {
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

function ps(pid, budget, trace) {
  const columns = darwin ? ['lstart', 'uid', 'stat', 'command'] : ['lstart', 'uid', 'stat'];
  const cap = budget(trace.psCapMs);
  const args = [darwin ? '-Eww' : '-ww', '-p', String(pid), ...columns.flatMap(column => ['-o', `${column}=`])];
  const options = {
    encoding: 'utf8',
    timeout: cap,
    killSignal: 'SIGKILL',
    stdio: ['ignore', 'pipe', 'pipe'],
    env: { ...process.env, LC_ALL: 'C', TZ: 'UTC0' },
  };
  const began = performance.now();
  // An invocation ID marks entry to execFileSync, not proof that the OS spawned a child.
  trace.current = {
    invocation: (trace.last?.invocation ?? 0) + 1, observation: trace.phase, attempt: trace.attempt,
    cap_ms: cap, outcome: 'error',
  };
  let text;
  try {
    text = execFileSync('ps', args, options);
  } catch (error) {
    finishInvocation(trace, began, error);
    throw error;
  }
  finishInvocation(trace, began);
  budget();
  try {
    const tokens = text.match(/\S+/g) ?? [];
    trace.shape = `output=${text.length ? 'nonempty' : 'empty'} chars=${Array.from(text).length} bytes=${Buffer.byteLength(text)} lines=${text.length ? text.split('\n').length - Number(text.endsWith('\n')) : 0}`
      + ` header_five=${tokens.length >= 5} tokens=${tokens.length} numeric_tokens=${tokens.filter(token => /^\d+$/.test(token)).length}`
      + ` uid_numeric=${/^\d+$/.test(tokens[5] ?? '')} stat_uppercase=${/^[A-Z]\S*$/.test(tokens[6] ?? '')}`;
  } catch {
    // Diagnostic bookkeeping must never replace an inspection failure or change its classification.
  }
  return text.trim();
}

function command(pid, tail) {
  if (process.platform === 'linux') {
    return {
      args: fs.readFileSync(`/proc/${pid}/cmdline`, 'utf8').split('\0').filter(Boolean),
      env: fs.readFileSync(`/proc/${pid}/environ`, 'utf8').split('\0').filter(Boolean),
    };
  }
  if (!darwin) throw new Error(`unsupported process inspection: ${process.platform}`);
  // ps appends the environment after argv. Expected long-lived commands have no KEY=value
  // positional arguments; ambiguous whitespace in resource paths is rejected by the identity check.
  const boundary = tail.search(/ [A-Za-z_][A-Za-z0-9_]*=/);
  return {
    args: (boundary < 0 ? tail : tail.slice(0, boundary)).split(/\s+/).filter(Boolean),
    env: boundary < 0 ? [] : tail.slice(boundary + 1).split(/\s(?=[A-Za-z_][A-Za-z0-9_]*=)/),
  };
}

// Darwin gets birth, uid, state and command from one ps run. Linux adds /proc birth ticks and
// command/environment reads; paired observations must agree before an identity can be returned.
function observe(pid, budget, trace) {
  const text = ps(pid, budget, trace);
  const row = ROW.exec(text);
  if (!row) {
    const error = new Error(`unreadable process row for ${pid}`);
    if (text.length > 0) unmatchedRowErrors.add(error);
    throw error;
  }
  const birth = process.platform === 'linux'
    ? fs.readFileSync(`/proc/${pid}/stat`, 'utf8').split(') ').pop().split(' ')[19]
    : '';
  const zombie = row[3].startsWith('Z');
  return {
    stamp: `${row[1].split(/\s+/).join(' ')} ${row[2]}:${birth}`,
    uid: Number(row[2]),
    zombie,
    details: zombie ? null : command(pid, row[4] ?? ''),
  };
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
    seen = observe(pid, budget, trace);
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
  if ((error.status === 1 || error.code === 'ENOENT' || error.code === 'ESRCH') && !alive(pid)) {
    return { kind: 'gone' };
  }
  if (attempt !== 2 || postSignalOwned !== true || !unmatchedRowErrors.has(error)) throw error;
  // An unmatched row proves nothing. After a signal attempt, accept only the probe's native-shaped ESRCH
  // as independent absence evidence; neither an unknown probe result nor a late result qualifies.
  trace.probe = 'not-reached-deadline';
  budget();
  let absent = false;
  try {
    process.kill(pid, 0);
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
    if (!alive(pid)) return { kind: 'gone' };
    try {
      return inspect(pid, budget, evidence, trace);
    } catch (error) {
      budget();
      if ((error.code === 'ETIMEDOUT' || unmatchedRowErrors.has(error)) && trace.attempt === 1) continue;
      return resolveFailure(pid, budget, error, trace.attempt, postSignalOwned, trace);
    }
  }
}

function remaining(budget) {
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

function annotate(error, pid, trace, elapsed, left) {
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

// Attach an allowlisted diagnostic when possible; the default still throws the original error.
// Opted-in post-signal callers get an unobserved result for a final branded row, not proof of exit.
export function process_snapshot(pid, budget = stop_budget(), { postSignalOwned = false, unobservedOnUnmatchedRow = false, psCapMs = 2000 } = {}) {
  const trace = { began: performance.now(), probe: 'not-eligible', psCapMs };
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
