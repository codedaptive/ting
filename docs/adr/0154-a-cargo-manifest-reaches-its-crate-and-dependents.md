# 0154. A Cargo manifest reaches its crate and the crates that depend on it

- Date of the decision: 2026-12-21
- Decided by: the designer, on resolve's measurement (Coord-resolve, `workcrews/resolve/ledger/reports/copied-refs-measure.md`
  section 3) through Orc-Ting (#30667), while Bob was away. It changes the wording of the locked 1.2 design (ADR 0150,
  creator #30062), not its answers. Bob reviews it on his return.
- Status: for 1.2.0, and as a bug fix on the 1.1.x line, whose text already says it (dev rule 11 :126, rule 62 :450).

## What changed in the spec

- **Rule 11, What a layer resolves again.** An override records a module-configuration file as the part of the reach
  that holds it, not a language's configuration. A new bullet, What a module-configuration file reaches, says which
  references each file reaches:
  - a crate's Cargo manifest reaches the Rust references in its crate and in every crate whose dependency closure takes
    that crate in, in the crate graph before the change or after it;
  - a workspace's root manifest reaches every crate through its member list, and, through its workspace dependencies,
    each crate that inherits one that changed;
  - a Rust file in no crate is reached by every Cargo manifest;
  - every other module-configuration file (`go.mod`, a compilation database, the `tsconfig.json` and `jsconfig.json`
    chains) still reaches every reference of its language.
- **Rule 11, A layer's job and A catch-up over a move below** (steps 5, 8 and 9) take the files and what they reach in
  place of languages.
- **Rule 62.** The `[lib]` name line points at the new bullet.

## Why

- **The text already said it twice.** Rule 11 defines the reach as the references one index's sync would reach from
  the layer's differences, and rule 62 says a manifest change resolves again "the files that depend on it". The 1.2
  wording made the part a whole language, which reaches more than either.
- **The cost was measured.** One changed manifest (`crates/tessera/Cargo.toml`, which no crate depends on) made a
  layer's job resolve every Rust reference again: about 592,000, and about 28 minutes, past the 20-minute deadline.
  The references whose crate's closure takes that manifest in are about 113,000: about 2 minutes (resolve's model from
  the measured split, not a timed run). The code requeues by language today
  (`crates/index/src/engine/module_config_step.rs:29-36` at `2eba6de0dc`).
- **No answer changes.** A reference whose crate's dependency closure does not take in the changed crate binds the
  same before and after, so one index synced with the same change gives the same answer (Merged answers). The
  resolver reads dependencies per crate and binds through their closure
  (`crates/resolve/src/rust/cargo/rust_crate_graph_of.rs:37-55`, and `reach_of` for the closure, per resolve's report).

## Choices the designer made

- **The graph before and after.** A dependency that is removed takes the crate out of its dependents' closures, and one
  that is added brings it in. Either side's dependents may bind otherwise, so both are reached.
- **The workspace root.** Its member list decides which crates exist, so a change there reaches the members that
  entered or left and the crates whose closure takes one of them in, before or after. Its workspace dependencies
  change only the crates that inherit a changed key, and their dependents (`DependencyKind::Workspace`,
  `crates/resolve-base/src/module_config/cargo_manifest_fields.rs:25-41`). The first wording said a member-list change
  reached every crate; Coord-resolve's reading (#30693) is the narrower one and was taken the same day.
- **The closure is the resolver's.** It follows the dependencies the Rust resolver binds through, normal ones today
  (`crates/resolve/src/rust/cargo/rust_crate_graph_of.rs:51-53`). A manifest that is no crate of the graph reaches only
  the Rust files in no crate.
- **The graph before comes from the text the record took.** The record holds digests only
  (`crates/resolve-base/src/module_config/module_config_snapshot.rs:29-52`), so the earlier text is read again, from
  the recorded commit for instance. That text is used only when it gives the digest the record holds: a manifest left
  uncommitted when the record was taken differs from its commit. Otherwise the change reaches every Rust reference, as
  before this decision.
- **A Rust file in no crate** has no closure to read, so every manifest reaches it. There are few such files.
- **Other languages stay whole.** No measurement asked for them, and scoping a `go.mod`, a compilation database or a
  `tsconfig.json` chain needs its own reading of what each one reaches.
- **A new nested configuration is not looked for** (added the same day, Orc-Ting #30682, Kong via server #30680). The
  check before resolution reads the files the record names and those the root's own read reaches, as the fork's does
  (`docs/lanes/resolve.md:632-648`; fork `src/resolution/index.ts:255-358`, `:1216-1239`). A nested `tsconfig.json` or
  `go.mod` made later joins the record only once resolution reads it. The spec now says so, since a sync is promised
  to equal one index's sync (Merged answers), not a fresh build. Looking for new nested files at every sync would go
  beyond the fork, so it is held for Bob (inventory C14).

## What is left

- The code: sync and store (the reverse of the crate graph's closure; file-scoped forms of the rebind and requeue
  reads), in resolve's fix order B. Store's per-batch costs (order A) need no spec change.
