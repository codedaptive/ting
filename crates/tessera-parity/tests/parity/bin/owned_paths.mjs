import fs from 'node:fs';
import path from 'node:path';
import { safe_path } from './safe_path.mjs';
import { archive_tool_logs } from './archive_tool_logs.mjs';

function checkOwnership(root, identity, names) {
  const stat = safe_path(root);
  if (!stat.isDirectory() || `${stat.dev}:${stat.ino}` !== identity) throw new Error(`run ownership lost: ${root}`);
  for (const name of names) {
    if (!/^[a-z][a-z0-9-]*$/.test(name)) throw new Error(`not a direct resource name: ${name}`);
    const child = safe_path(path.join(root, name), true);
    if (child && !child.isDirectory()) throw new Error(`resource is not a directory: ${name}`);
  }
}

// The shell retains the exclusive root's inode, not a reusable on-disk marker. Only named
// disposable children are removed; delegated scenario folders and answer artifacts are never swept.
function owned_paths([action, root, identity, ...names]) {
  if (action === 'create') {
    if (safe_path(root, true)) throw new Error(`path already exists; choose a new run location: ${root}`);
    fs.mkdirSync(path.dirname(root), { recursive: true });
    safe_path(path.dirname(root));
    fs.mkdirSync(root, { mode: 0o700 });
    const stat = safe_path(root);
    process.stdout.write(`${stat.dev}:${stat.ino}\n`);
    return;
  }
  checkOwnership(root, identity, names);
  if (action === 'check') return;
  if (action !== 'clean') throw new Error(`unknown resource operation: ${action}`);
  archive_tool_logs(root, names, () => checkOwnership(root, identity, names));
  checkOwnership(root, identity, names);
  for (const name of names) fs.rmSync(path.join(root, name), { recursive: true, force: true });
}

try { owned_paths(process.argv.slice(2)); }
catch (error) { console.error(`parity: ${error.message}`); process.exitCode = 1; }
