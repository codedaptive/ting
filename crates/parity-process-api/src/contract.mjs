// Each fixture owns the process and supplies its own independent exit observer.
import assert from 'node:assert/strict';
import { constants } from 'node:os';

for (const signal of ['SIGTERM', 'SIGKILL']) {
  const { table, pid, exit, dispose } = await fixture();
  try {
    assert.ok(['linux', 'darwin'].includes(table.platform));
    assert.equal(table.kill(pid, 0), true);
    const row = table.ps(pid, 10000).trim().split(/\s+/);
    assert.equal(Number(row[5]), process.getuid());
    assert.match(row[6], /^[A-Y]/);
    assert.equal(table.kill(pid, signal), true);
    assert.equal(await exit(), signal);
    assert.throws(() => table.kill(pid, 0), {
      code: 'ESRCH', syscall: 'kill', errno: -constants.errno.ESRCH,
    });
    assert.throws(() => table.ps(pid, 10000), { status: 1 });
  } finally {
    dispose();
  }
}
