import fs from 'node:fs';
import path from 'node:path';

// Check every component with lstat: even a dangling or ancestor link must not grant ownership.
// With missing=true, return null at the first absent component for exclusive creation or absent-resource checks.
export function safe_path(file, missing = false) {
  if (!path.isAbsolute(file)) throw new Error(`not an absolute path: ${file}`);
  const absolute = path.resolve(file);
  let cursor = path.parse(absolute).root;
  const parts = absolute.slice(cursor.length).split(path.sep).filter(Boolean);
  let stat = fs.lstatSync(cursor);
  for (let i = 0; i < parts.length; i++) {
    cursor = path.join(cursor, parts[i]);
    try { stat = fs.lstatSync(cursor); }
    catch (error) {
      if (missing && error.code === 'ENOENT') return null;
      throw error;
    }
    if (stat.isSymbolicLink()) throw new Error(`linked path: ${cursor}`);
    if (i < parts.length - 1 && !stat.isDirectory()) throw new Error(`not a directory: ${cursor}`);
  }
  return stat;
}
