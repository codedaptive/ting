import fs from 'node:fs';
import path from 'node:path';
import { safe_path } from './safe_path.mjs';
import { archive_read_log } from './archive_read_log.mjs';
import { archive_copy_log } from './archive_copy_log.mjs';

function directoryIdentity(directory) {
  const stat = safe_path(directory);
  if (!stat.isDirectory()) throw new Error(`not an archive directory: ${directory}`);
  return `${stat.dev}:${stat.ino}`;
}

function logNames(state) {
  // Preserve every direct state log, including rotated logs, not just the two known fork roles.
  return fs.readdirSync(state).filter(name => /\.log(?:\..+)?$/.test(name)).sort();
}

// The index folders a resource can hold: Tessera's and the fork's. A run root holds one side's resources, so a
// resource holds one of them; one that holds both keeps them apart by folder.
const INDEX_FOLDERS = ['.ccting', '.codegraph'];

// The state's direct logs keep their names. A clone or index resource's `<index folder>/errors.log`, where an
// index run names the files it could not parse, becomes `<resource>-errors.log`, or `<resource>-<folder>-errors.log`
// (`repo-ccting-errors.log`) when the resource holds both. Every folder a source sits in is listed with its
// identity, so the boundaries can prove none was replaced.
function findSources(root, names) {
  const sources = [];
  const directories = [];
  const watch = directory => directories.push({ directory, identity: directoryIdentity(directory) });
  const state = path.join(root, 'state');
  if (safe_path(state, true)) {
    watch(state);
    for (const name of logNames(state)) sources.push({ file: path.join(state, name), target: name });
  }
  for (const name of names.filter(name => name !== 'state' && name !== 'home')) {
    const held = INDEX_FOLDERS.filter(folder => safe_path(path.join(root, name, folder, 'errors.log'), true));
    if (held.length > 0) watch(path.join(root, name));
    for (const folder of held) {
      const index = path.join(root, name, folder);
      watch(index);
      const target = held.length === 1 ? `${name}-errors.log` : `${name}-${folder.slice(1)}-errors.log`;
      sources.push({ file: path.join(index, 'errors.log'), target });
    }
  }
  const targets = sources.map(source => source.target);
  const twice = targets.find((target, i) => targets.indexOf(target) !== i);
  if (twice) throw new Error(`two tool logs would archive to one name: ${twice}`);
  return { sources, directories };
}

const targetList = sources => JSON.stringify(sources.map(source => source.target));

// Called only after confirmed stop. No disposable resource can be removed until every source
// and exclusive copy has been re-read and checked against its complete pre-copy proof.
export function archive_tool_logs(root, names, checkOwner) {
  try {
    checkOwner();
    const found = findSources(root, names);
    const sourceBoundary = () => {
      checkOwner();
      for (const { directory, identity } of found.directories) {
        if (directoryIdentity(directory) !== identity) throw new Error(`log folder replaced: ${directory}`);
      }
    };
    const sources = found.sources.map(source => {
      sourceBoundary();
      return { ...source, proof: archive_read_log(source.file) };
    });
    sourceBoundary();
    if (sources.length === 0) return; // A clone can fail before any tool has written a log.
    const destination = path.join(root, 'tool-logs');
    if (safe_path(destination, true)) throw new Error(`unowned tool log archive exists: ${destination}`);
    // No recursive mkdir and no on-disk ownership marker: an existing empty folder is unowned too.
    fs.mkdirSync(destination, { mode: 0o700 });
    const destinationIdentity = directoryIdentity(destination);
    const boundary = () => {
      sourceBoundary();
      if (directoryIdentity(destination) !== destinationIdentity) {
        throw new Error(`tool log archive replaced: ${destination}`);
      }
    };
    const copies = sources.map(({ file, target, proof }) => archive_copy_log(
      file, path.join(destination, target), proof, boundary));
    boundary();
    for (let i = 0; i < sources.length; i++) {
      boundary();
      archive_read_log(sources[i].file, sources[i].proof);
      archive_read_log(path.join(destination, sources[i].target), copies[i]);
    }
    boundary();
    if (targetList(findSources(root, names).sources) !== targetList(sources)) throw new Error('tool log set changed');
    boundary();
  } catch (error) {
    throw new Error(`tool log archive failed; retaining sources and resources: ${error.message}`);
  }
}
