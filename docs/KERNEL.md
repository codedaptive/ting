# The parsing kernel (`kernel/`)

Owned by lane extract. The parser is `codegraph-kernel` as published by team-codegraph, pinned by commit and
copied unchanged (`MISSION-tessera-2026-10-30.md`, "What it's built from", item 1). A fix goes to team-codegraph, and
Ting moves its pin; Ting carries no change of its own.

## Provenance

- **Pinned source:** team-codegraph's fork, <https://github.com/codedaptive/codegraph>, branch `ours`, directory
  `codegraph-kernel/`.
- **Pin:** `3a29693b` (moved 2026-12-21; before it `e338c28355`). `kernel/` holds that commit's `codegraph-kernel/`
  byte for byte, upstream's col16 per-line UTF-16 cache (`kernel/src/col16_cache.rs`) included.
- **To move the pin:** copy `codegraph-kernel/` from the new commit unchanged
  (`git subtree pull --prefix=kernel --squash` from a split of that commit), and update the pin above in the same
  commit.

## How it is compiled

Upstream's `lib.rs` is the Node layer (napi), so `kernel/src/lib.rs` is not compiled. The `kernel` crate's root,
`crates/kernel/src/lib.rs`, takes its place: it mounts every other kernel module straight from `kernel/src/` (the
modules call each other as `crate::<module>`, so they sit at the crate root, `col16_cache` included) and defines the
`stack_guard!` macro. Upstream's test-only modules (`emit_rows`, `swift_raw_string_tests`) are not mounted: the case
they test, Swift raw multi-line strings keeping method ownership, is proven by extract's test of `extract_file`. The seven grammars the kernel vendors as C (kotlin, lua, scala, dart, swift, and typescript
and tsx, which keep upstream's layout, `kernel/grammars/typescript/<name>/src`) are compiled by a crate of their own
at the repo root, `kernel-grammars/`: its `build.rs` compiles them as `kernel/build.rs` does, without its napi line, and the
`kernel` crate links it. The same crate compiles the grammars of the languages the kernel lacks
(`kernel-grammars/grammars/`; cobol's `scanner.c` carries a build-only MSVC patch, listed in
`kernel-grammars/grammars/SOURCES`). The dependency lines in the workspace `Cargo.toml` are upstream's from
`kernel/Cargo.toml`, napi left out; `Cargo.lock` started from `kernel/Cargo.lock`.
`src/extract` is the entry point to the mounted modules (upstream's `extract_file` is the model).

## License and attribution

The kernel is Copyright (c) 2026 Colby Mchenry, MIT licensed. Its vendored grammars carry their own `LICENSE` files
under `kernel/grammars/<name>/`. The upstream license text, as shipped at the commit above:

    MIT License

    Copyright (c) 2026 Colby Mchenry

    Permission is hereby granted, free of charge, to any person obtaining a copy
    of this software and associated documentation files (the "Software"), to deal
    in the Software without restriction, including without limitation the rights
    to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
    copies of the Software, and to permit persons to whom the Software is
    furnished to do so, subject to the following conditions:

    The above copyright notice and this permission notice shall be included in all
    copies or substantial portions of the Software.

    THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
    IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
    FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
    AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
    LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
    OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
    SOFTWARE.

## Known difference from the TypeScript fork

Ting's kernel and the pinned fork's kernel are the same code. The TypeScript fork ships no kernel `.node`, so its
extraction is the wasm/TypeScript path. Parity records the languages where answers differ because of this.

An answer that differs only because the reference fork extracts through its wasm path is a known difference, not a
parity failure (MISSION, "Done", item 1). The rows are in `crates/tessera/tests/parity/known-differences.tsv`.
