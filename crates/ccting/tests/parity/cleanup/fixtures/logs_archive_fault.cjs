// Local fault injection in the copied harness's cleanup process only. No production fault switch.
const fs = require('node:fs');
const path = require('node:path');

if (path.basename(process.argv[1] || '') === 'owned_paths.mjs' && process.argv[2] === 'clean') {
  const open = fs.openSync;
  fs.openSync = function (file, flags, ...args) {
    if (typeof file === 'string' && file.endsWith('/tool-logs/server.log') &&
        typeof flags === 'number' && (flags & fs.constants.O_CREAT)) {
      const builder = path.join(path.dirname(file), 'builder.log');
      if (fs.readFileSync(builder, 'utf8') !== 'builder log: cold build\n') {
        throw new Error('fault precondition: first archive is not complete');
      }
      fs.appendFileSync(path.join(process.env.FAKE_DIR, 'fake.log'), 'archive-first-copy-proved\n');
      if (process.env.LOGS_ADVERSARY === 'copy-failure') throw new Error('injected second archive I/O failure');
      if (process.env.LOGS_ADVERSARY === 'copy-tamper') fs.writeFileSync(builder, 'tampered archive\n');
    }
    return open.call(this, file, flags, ...args);
  };
}
