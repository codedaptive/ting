# Contributing to Ting

Thank you for your interest in Ting. This document says how to report a problem, where a fix belongs, and how
the code is built, tested and written.

The short version: **issues are welcome now.** Ting is released, version 1.0.0, under the MIT License
([`LICENSE`](LICENSE)). Open an issue before you write code for a pull request.

---

## Issues: tell us what you saw

The most useful report today is a wrong answer. Ting is checked against CodeGraph, answer for answer, and a
case where the two differ, or where Ting is simply wrong about your code, is exactly what that work needs.

A good issue includes:

- the command or MCP tool and its arguments;
- what Ting answered and what you expected;
- the smallest piece of code that shows it, and its language;
- `ccting --version`, or the commit you built, and your platform.

A missed or wrong call edge is worth reporting even when `ccting suspects` already lists it.

---

## Where a fix belongs

Not every fix belongs in this repository.

| The problem is in | The fix goes to |
|---|---|
| The parsing kernel, `kernel/` | Codedaptive's fork of CodeGraph, [codedaptive/codegraph](https://github.com/codedaptive/codegraph), `codegraph-kernel/`. This copy is used unchanged ([`docs/KERNEL.md`](docs/KERNEL.md)) |
| A vendored grammar under `kernel/grammars/` or `kernel-grammars/grammars/` | That grammar's own repository. `kernel-grammars/grammars/SOURCES` names each one and the commit it was taken at |
| Moot's PersistenceKit, QueueKit or CorpusKit | The Moot library repositories |
| Everything under `crates/` | Here |

---

## Build and test

A fresh clone builds and tests with plain cargo. You need a stable Rust toolchain, a C compiler (the vendored
grammars are C), `git` and network access for the public git dependencies:

```bash
git clone https://github.com/codedaptive/ting
cd ting
cargo build --release --locked -p ccting --bin ccting    # target/release/ccting
cargo test --locked -p <crate>                          # one crate's tests, for example name-segments
cargo check --workspace --all-targets
cargo fmt
```

A fresh clone of `main` at `8527ec1b` built this way in 6 min 53 s on an Apple Silicon Mac.

The maintainers use these `make` targets, which also need `make` and `python3`:

| Purpose | Command |
|---|---|
| Type-check the whole workspace | `make check` |
| Type-check one crate | `make check DIR=crates/<crate>` |
| Format | `make fmt` |
| One crate's unit tests | `make test-one DIR=crates/<crate>` |
| One module's unit tests | `make test-one DIR=crates/<crate>/src/<module>` |
| One test by name | add `CARGO_TEST_ARGS=<name>` |
| One crate's integration tests | `make test-one DIR=crates/<crate> GROUP=integration` |
| One integration target | `make test-one DIR=crates/<crate>/tests/<target> GROUP=integration` |
| One crate's validation tests (release build) | `make test-one DIR=crates/<crate> GROUP=validation` |
| Every crate in a group | `make test-group GROUP=integration` |
| A debug binary | `make bin` |
| The release binary | `make bin-release` |
| Files over the size guideline | `make lines DIR=crates/<crate>` |

Every dependency is public; Moot's Kits come from Moot's public SDK release by git tag. The README's
[Contribute](README.md#contribute) section has the same path.

### Three kinds of test

- **Unit** tests sit beside the code they test and run in milliseconds. A unit test is expected to touch no git,
  file system, process, clock or network; one that does belongs in the integration group.
- **Integration** tests exercise pieces working together: a library's `integration` modules and the test targets
  in a crate's `tests/` folder. Tests that cross crates live in `crates/ccting/tests/`.
- **Validation** tests run in release, from a crate's `tests/validation` target.

A test proves that the code produces an outcome. It never measures how fast.

---

## How the code is written

Ting's own code, everything under `crates/`, follows a small-files rule
([`docs/CHARTER-small-code-files-2026-10-30.md`](docs/CHARTER-small-code-files-2026-10-30.md)):

- **One public symbol per file.** A file holds one public function, type or trait and the private helpers only it
  uses. A type's methods each get their own file. The file is named after its symbol in snake_case.
- **One objective per file,** with about 150 lines of code as the rough ceiling. Comments, blank lines and test
  files do not count. `make lines` prints the files over it.
- **A sibling test file** for each source file: `open_database.rs` has `open_database_tests.rs`.
- **`mod.rs` and `lib.rs` are bridges.** They declare a folder's files and re-export its public symbols.
- **A crate depends only on crates below it.** A new dependency upward is a design question; raise it in an issue.
- **A function lives at the lowest level that covers all its callers.** When a second crate needs it, it moves to
  a shared crate instead of being copied.

Two more things reviewers look for:

- **Comments say what the code does now** and why a non-obvious choice was made. No history, and no promise the
  code does not keep.
- **Output text is behaviour.** Ting's messages follow CodeGraph's wording, under Ting's own names, so that the two
  can be compared.
  Changing the wording of a message, a help text or a tool answer is a behaviour change; say so in the pull
  request.

The kernel under `kernel/` and the vendored grammars are not Ting's code and are not edited here.

---

## Pull requests

Keep a change focused, include the tests that prove it, and describe what it does and why. Run
`cargo check --workspace --all-targets` (or `make check`), `cargo fmt` and the tests of the crates you touched
before you open it. Contributions are accepted under the MIT License ([`LICENSE`](LICENSE)).

---

## Reporting security issues

**Do not report a security problem in a public issue.** Use GitHub's "Report a vulnerability" form under this
repository's Security tab, or email <security@codedaptive.com>. [`SECURITY.md`](SECURITY.md) has the full policy.

---

## A note on conduct

Engage in good faith, assume good faith in others, and keep discussion focused on the work.
