# Deferred extraction fork answers

Reproduce the wasm-walker answers from packaged codegraph **1.6.2-sm.12**,
fork commit **4fdda779**, and compare Tessera against the 104 deferred files
in mootx01-ce at **4e076e80**. Use Node.js 22.12 or newer and npm.
Run commands from the Tessera repository root; use absolute paths for the
package, corpus and answer directories. Scratch examples below use `/tmp`.

## 1. Install the pinned fork package

Obtain the codegraph release `colbymchenry-codegraph-1.6.2-sm.12.tgz`.
Keep the tarball in a directory of your choice.
Install into a fresh directory (replace the prefix and tarball as needed):

```sh
npm install --offline --ignore-scripts --prefix /tmp/defer-followups-fork2 /path/to/releases/colbymchenry-codegraph-1.6.2-sm.12.tgz
```

The package directory passed to the harness is
`/tmp/defer-followups-fork2/node_modules/@colbymchenry/codegraph`, not the
installation prefix. Offline installation requires its dependencies in npm's
cache. The release is packed **without the native kernel**, so
`extractFromSource` takes the wasm walker path.

Without the tarball, use a disposable clone of the fork at `4fdda779`, install
its build dependencies and build its distribution and wasm assets using its
package scripts. Set `package.json`'s version to `1.6.2-sm.12`, ensure no
native kernel binary is included,
and run `npm pack --ignore-scripts` there. Install that tarball as above; do not
build or repack in a shared fork checkout.

## 2. Regenerate a fixture golden

The fork answers are `crates/extract-golden/tests/extract/golden/defer_fallback/*.json`.

For example, to regenerate the fork's `deferred.c.json`:

```sh
node crates/extract-golden/tests/extract/defer_recipe/fork-extract.js /tmp/defer-followups-fork2/node_modules/@colbymchenry/codegraph crates/extract-golden/tests/extract/fixtures/defer_fallback deferred.c c > /tmp/defer-followups-deferred.c.json
```

The Swift fixtures `defer_fallback.rs` checks (`declarations.swift`,
`composition.swift`) and `TortureWrappedCalls.swift` are answered by
codegraph-kernel **e338c283** (tree-sitter-swift 0.7.4) instead: the same
calls as the harness, made against a fork checkout at e338c283 with its `dist`
built and no native kernel, with `CODEGRAPH_KERNEL_LANGS=none`. The harness
refuses that checkout's version, so run its calls directly.

Compare parsed JSON with the corresponding golden before replacing it.
Use the fixture's **filename** as the relative-path argument, not its absolute
path or its path from the repository root: node IDs hash that argument.
For other fixtures, languages are `.swift` → `swift`, `.rs` → `rust`,
`.c` and `.h` → `c`, `.cpp` and `.metal` → `cpp`, `.cs` → `csharp`.
Only fixtures with a corresponding fork golden are part of this recipe.

The CommonJS harness requires `dist/extraction/grammars.js` and
`dist/extraction/tree-sitter.js`, calls `initGrammars()`, loads each language
with `loadGrammarsForLanguages([lang])`, and calls
`extractFromSource(relativePath, source, lang)`. It removes each node's
`updatedAt` and writes `{nodes, edges, unresolvedReferences, errors}` with
`JSON.stringify(..., null, 1)`. Any package version other than `1.6.2-sm.12`
is refused with a nonzero exit.

## 3. Clone the corpus and generate its answers

```sh
git clone https://github.com/codedaptive/mootx01-ce.git /tmp/defer-followups-corpus
git -C /tmp/defer-followups-corpus checkout 4e076e80
node crates/extract-golden/tests/extract/defer_recipe/fork-extract.js /tmp/defer-followups-fork2/node_modules/@colbymchenry/codegraph /tmp/defer-followups-corpus --list crates/extract-golden/tests/extract/defer_recipe/defer-list.txt /tmp/defer-followups-answers
du -sh /tmp/defer-followups-answers
```

Alternatively, clone from any local clone containing `4e076e80`; check out the
commit only in the new clone, never in the source clone.
`defer-list.txt` contains exactly **104 paths: 101 .swift, 1 .rs, 1 .h,
1 .metal**. List mode uses the same mapping as `defer_corpus.rs`:
`swift` → `swift`, `rs` → `rust`, `h` → `c`, `metal` → `cpp`.
Each answer is named `<relative-path with / replaced by __>.json` in the
answers directory. The harness prints `Wrote 104 answers` on completion.

## 4. Run the corpus comparison

The `extract-language` integration test
`defer_fallback::deferred_files_match_the_forks_walkers_in_emission_order`
always compares the checked-in fixtures. To extend that run to the 104 external
files, set both directories before recording with cjin. Supplying only one
directory fails the test.

```sh
export DEFER_CORPUS_CLONE=/tmp/defer-followups-corpus
export DEFER_CORPUS_ANSWERS=/tmp/defer-followups-answers
cjin prove --record
```

Use a fresh cjin state directory for the comparison and include
`crates/extract-language` in the runner roots. A cached result from a run
without the external inputs gives no evidence about the corpus.
Check the comparison output for the file count and exact matches.

It reports per-file matches and mismatches and totals `files`, `ok`, `nodes`,
`edges`, `refs`, and `exact`. Extraction errors, panics or a count other than
104 fail the test. The recorded run was `files=104 ok=104 nodes=4955 edges=5317
refs=24925 exact=104`: no mismatches. A mismatch does not fail the test: a
PASS means the corpus extracted, not that all 104 answers were exact matches.

## Why the inputs stay external

The sources belong to another repository and the 104 fork answers are large
JSON files. Neither is committed here. The pinned commit, tracked path list,
harness and recipe let another developer reproduce them without copying that
repository's code or the generated answer bulk into Tessera.
