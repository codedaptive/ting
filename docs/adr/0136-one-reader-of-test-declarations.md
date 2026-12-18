# 0136. One reader of test declarations, in a crate Jin links

- Date of the decision: 2026-12-18
- Decided by: Bob, 10:4x (creator #27877): a small library crate in Ting's workspace reads the `codechi:test` level
  line (rule 68) and finds where a test name is declared; Ting uses it and Jin links it. One reader, in the lowest
  library, with no duplicate. The interface is the designer's, written while Bob was away. It is Ting 1.1.4 item 11
  on Orc-Ting's list.

## What changed in the spec

- **New rule 72**, in a section of its own at the end of the spec.
  - The crate is `test-declarations`. It has no dependencies, does no IO and keeps no state.
  - It has three functions. `CommentForms::of` gives a language's comment forms by Ting's language name.
    `declared_level` gives rule 68's level. `declarations` lists the Rust `fn` and Swift `func` declarations that
    carry the names given, each with its line and owning type.
  - It is the only reader of rule 68's line in Ting, and every level Ting gives is unchanged.
  - Jin links it at a Ting release.

## Why

- **One reader.** Ting reads the level line in `crates/extract-base/src/test_level.rs`. Jin reads it again, and asks
  `ccting query` and `ccting grep` where a test is declared, so placing a test waits on Ting's server. With one pure
  reader that both link, the two cannot disagree, and Jin can place tests without asking Ting (Bob: Ting never stops
  a proof).
- **Lowest level** (house design rule 1). The reader needs nothing from Ting's index or store. It sits below
  `extract-base`, its one caller in Ting, as a crate with no dependencies.

## Choices the designer made

- **Written before Designer-Jin answered.** Bob asked for the interface to be agreed with Designer-Jin first, then
  ordered every 1.1.4 item started at once (creator #28101). Designer-Jin had not yet answered the proposal
  (`Designer-Ting/ledger/reports/test-declarations-crate-2026-12-18.md`), so the rule states the proposal as written.
  A change Designer-Jin asks for is a change to rule 72, carried by a later release.
- **The crate's home is the extract lane,** beside the reader it replaces. Its only caller in Ting is extraction. The
  workspace member and the lane's list of crates belong to Orc-Ting and creator.
- **Languages by Ting's names.** `CommentForms::of` takes the name `Language::as_str` gives (`rust`, `python`, ...).
  The crate keeps no table from paths to languages, so Ting's language detection has no second copy. A caller that
  knows its runner's language passes that name.
- **`declared_level` gives today's answer.** The rules for a byte-order mark, a `#!` first line, `#![` and one-line
  block comments are those of `test_level.rs` at `a01c5f4ec1`. Moving the reader changes no level.
- **`declarations` covers Rust and Swift only.** Cargo and Swift name a test without its file; the other runners Jin
  uses give the file. Ting does not call `declarations` yet. It is in the crate because Bob put finding a declared
  test there, so that it is never written twice.
- **What stays with each caller.** Which files to read, batching, Jin's placing rules (module-path guesses, shared
  names, falling back to a whole target), and what a level means. The crate answers from one text and decides
  nothing.
