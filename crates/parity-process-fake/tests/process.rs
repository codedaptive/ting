use parity_process_fake::TABLE;

#[test]
fn process_lifetime() {
    parity_process_api::check_process_table(&format!("{TABLE}\n{}", r#"
function fixture() {
  const pid = 123;
  const row = `Mon Nov  3 10:00:00 2026 ${process.getuid()} S sleep 60`;
  const model = processTable([[pid, { row }]]);
  return {
    table: model.table, pid, dispose() {},
    exit: () => !model.live.has(pid) && model.signals[0][1],
  };
}
"#));
}

#[test]
fn read_deadline_and_ignored_term() {
    let script = format!("{TABLE}\n{}", r#"
import assert from 'node:assert/strict';
const entries = [[1, { row: 'one', ignoreTerm: true }], [2, { row: 'two' }]];
const { table, now, sleep, signals, lookups } = processTable(entries, (_, n) => {
  if (n === 3) return { status: 2, stderr: 'bad read' };
  return { delay: 5 };
});
assert.equal(table.ps(2, 6), 'two');
assert.throws(() => table.ps(1, 5), { code: 'ETIMEDOUT', signal: 'SIGKILL' });
assert.throws(() => table.ps(1, 6), { status: 2, message: 'bad read' });
assert.throws(() => table.ps(2, 4), { code: 'ETIMEDOUT' });
assert.equal(now(), 14);
sleep(10);
assert.equal(now(), 24);
assert.deepEqual(lookups.map(r => r.outcome), ['success', 'timeout', 'exit', 'timeout']);
table.kill(1, 'SIGTERM');
assert.equal(table.kill(1, 0), true);
table.kill(1, 'SIGKILL');
assert.throws(() => table.kill(1, 0), { code: 'ESRCH' });
assert.equal(table.kill(2, 0), true);
assert.deepEqual(signals, [[1, 'SIGTERM'], [1, 'SIGKILL']]);
"#);
    let output = std::process::Command::new("node")
        .args(["--input-type=module", "-e", &script]).output().unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
}
