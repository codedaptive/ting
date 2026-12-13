import fs from 'node:fs';
import { createHash } from 'node:crypto';
import { safe_path } from './safe_path.mjs';

function stamp(stat) {
  if (!stat.isFile() || stat.nlink !== 1) throw new Error('tool log is not a single-link regular file');
  return `${stat.dev}:${stat.ino}:${stat.size}:${stat.mtimeMs}:${stat.ctimeMs}`;
}

// Hash a stable, link-free file through its descriptor. The optional consumer copies those same
// bytes, rather than reopening a pathname that could name a different source by copy time.
export function archive_read_log(file, expected = null, consume = () => {}) {
  const original = safe_path(file);
  const before = stamp(original);
  if (expected && expected.stamp !== before) throw new Error(`tool log changed: ${file}`);
  const fd = fs.openSync(file, fs.constants.O_RDONLY | fs.constants.O_NOFOLLOW | fs.constants.O_NONBLOCK);
  try {
    if (stamp(fs.fstatSync(fd)) !== before) throw new Error(`tool log replaced: ${file}`);
    const hash = createHash('sha256');
    // Bounded memory even for a long builder run; a short read is not necessarily EOF.
    const buffer = Buffer.alloc(64 * 1024);
    let count;
    while ((count = fs.readSync(fd, buffer, 0, buffer.length, null)) !== 0) {
      hash.update(buffer.subarray(0, count));
      consume(buffer.subarray(0, count));
    }
    if (stamp(fs.fstatSync(fd)) !== before || stamp(safe_path(file)) !== before) {
      throw new Error(`tool log changed while reading: ${file}`);
    }
    const digest = hash.digest('hex');
    if (expected && expected.digest !== digest) throw new Error(`tool log bytes changed: ${file}`);
    return { stamp: before, digest, identity: `${original.dev}:${original.ino}` };
  } finally {
    fs.closeSync(fd);
  }
}
