//! Exercise the same process contract against an owned child of the real adapter.
#![cfg(unix)]

#[test]
fn process_lifetime() {
    parity_process_api::check_process_table(concat!(
        include_str!("parity/tool/system_processes.mjs"), r#"
import { spawn } from 'node:child_process';
import { once } from 'node:events';

async function fixture() {
  const child = spawn('/bin/sleep', ['60'], { stdio: 'ignore' });
  const exited = once(child, 'exit');
  await once(child, 'spawn');
  return {
    table: systemProcesses, pid: child.pid,
    exit: async () => (await exited)[1],
    dispose: () => { if (child.exitCode === null && !child.signalCode) child.kill('SIGKILL'); },
  };
}
"#));
}
