import fs from 'node:fs';
import { safe_path } from './safe_path.mjs';
import { archive_read_log } from './archive_read_log.mjs';

function writeAll(fd, bytes) {
  let offset = 0;
  while (offset < bytes.length) {
    const count = fs.writeSync(fd, bytes, offset, bytes.length - offset);
    if (count === 0) throw new Error('tool log archive write made no progress');
    offset += count;
  }
}

// Never rename a source or roll back a pathname on failure: all sources survive until the entire
// archive is proved, and even a partially written new artifact is useful failure evidence.
export function archive_copy_log(source, destination, expected, boundary) {
  boundary();
  const fd = fs.openSync(destination,
    fs.constants.O_WRONLY | fs.constants.O_CREAT | fs.constants.O_EXCL | fs.constants.O_NOFOLLOW, 0o600);
  let identity;
  try {
    archive_read_log(source, expected, bytes => writeAll(fd, bytes));
    fs.fsyncSync(fd);
    boundary();
    const opened = fs.fstatSync(fd);
    identity = `${opened.dev}:${opened.ino}`;
    const named = safe_path(destination);
    if (!opened.isFile() || opened.nlink !== 1 || opened.dev !== named.dev || opened.ino !== named.ino) {
      throw new Error(`tool log archive replaced: ${destination}`);
    }
  } finally {
    fs.closeSync(fd);
  }
  boundary();
  const proof = archive_read_log(destination);
  if (proof.identity !== identity || proof.digest !== expected.digest) {
    throw new Error(`tool log archive differs or was replaced: ${destination}`);
  }
  return proof;
}
