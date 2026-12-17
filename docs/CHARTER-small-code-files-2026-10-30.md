# Small code files

This charter applies to Ting and new code written alongside it. Keep a source file small enough that a reviewer or
coding agent can read its purpose, implementation and private helpers together.
Keep the [upstream parsing kernel](KERNEL.md) unchanged. Use the Moot libraries as supplied.

## One public symbol per file

Give each file one job. A file holds one public function, type or trait and the private helpers
only it uses. Give each method its own file and its own Rust `impl` block.

Name Rust files after the symbol in snake case. For example, the function `parse_install_args`
lives in [parse_install_args.rs](../crates/cli-host-harness/src/parse_install_args.rs).
Follow the module hierarchy when naming folders. Use `mod.rs` for a module and `lib.rs` for a
library root to declare files and re-export public symbols.

## Size guideline

Aim for about 150 lines of code or fewer after running rustfmt with its defaults. Count a statement
that wraps across several lines once. Exclude blank lines, comments, tests and test fixtures.
Run `make lines DIR=crates/cli-host-harness` to list files over the guideline in the installer example.

Reviewers judge whether the file has one purpose. The count is a guideline. Builds and pushes
do not enforce it. Keep statements readable. When a file has several purposes or runs well past
the guideline, the lead for that area (the zone lead) decides how to split it. Split older oversized
files when you next change them. If the lead approves an exception, explain it in the file header.

## Where a function belongs

Keep a function in the lowest library that serves all its callers. In this project, a library
that groups related operations is also called a *kit*.

- Keep a function private to a kit when all callers belong to it.
- Share one implementation within a product when several of its kits call the function.
- Share one implementation across products when they use the same behavior.

When another kit needs a function, move it to the shared library that covers both callers.
The project coordinator (the orchestrator) approves each move into shared code. Keep similar functions
separate while their behavior differs.

## Tests

Give each source file a sibling test file named after the symbol and ending in `_tests.rs`.
Declare it as a test-only module in `mod.rs`. Exercise interactions through the crate's
public interface in its `tests` directory. For example, the installer's
[contract test](../crates/cli-host-harness/tests/contract.rs) includes
[the argument parser cases](../crates/cli-host-harness/tests/cases/parse_install_args_tests.rs).
