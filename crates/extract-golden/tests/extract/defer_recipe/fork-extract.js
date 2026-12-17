// Fork wasm-walker answers from codegraph 1.6.2-sm.12 (4fdda779).
// Installation, fixtures and corpus usage are documented in README.md beside this file.
'use strict';

const fs = require('fs');
const path = require('path');

async function main() {
  const [packageDir, sourceRoot, relativePath, languageOrList, answersDir] = process.argv.slice(2);
  if (![4, 5].includes(process.argv.length - 2)) {
    throw new Error('Usage: node fork-extract.js <codegraph-package-dir> <source-root> <relative-path> <language>\n' +
      '   or: node fork-extract.js <codegraph-package-dir> <source-root> --list <list-file> <answers-dir>');
  }
  const pkg = path.resolve(packageDir);
  if (JSON.parse(fs.readFileSync(path.join(pkg, 'package.json'), 'utf8')).version !== '1.6.2-sm.12') {
    throw new Error('Expected codegraph package version 1.6.2-sm.12 (4fdda779)');
  }
  const { initGrammars, loadGrammarsForLanguages } = require(path.join(pkg, 'dist/extraction/grammars.js'));
  const { extractFromSource } = require(path.join(pkg, 'dist/extraction/tree-sitter.js'));
  await initGrammars();

  async function answer(file, lang) {
    await loadGrammarsForLanguages([lang]);
    const { nodes, edges, unresolvedReferences, errors } = extractFromSource(
      file, fs.readFileSync(path.join(sourceRoot, file), 'utf8'), lang);
    for (const node of nodes) delete node.updatedAt;
    return JSON.stringify({ nodes, edges, unresolvedReferences, errors }, null, 1);
  }

  if (relativePath !== '--list') {
    process.stdout.write(await answer(relativePath, languageOrList));
    return;
  }
  const files = fs.readFileSync(languageOrList, 'utf8').split(/\r?\n/).filter(Boolean);
  fs.mkdirSync(answersDir, { recursive: true });
  for (const file of files) {
    const lang = { swift: 'swift', rs: 'rust', h: 'c', metal: 'cpp' }[file.split('.').pop()];
    if (!lang) throw new Error(`Unknown corpus extension: ${file}`);
    fs.writeFileSync(path.join(answersDir, `${file.replaceAll('/', '__')}.json`), await answer(file, lang));
  }
  process.stdout.write(`Wrote ${files.length} answers\n`);
}

main().catch(error => {
  console.error(error.message);
  process.exitCode = 1;
});
