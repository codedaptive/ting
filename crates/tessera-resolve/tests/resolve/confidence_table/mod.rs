//! The confidence table (spec rule 51): each resolution method, and each case inside one, gives its
//! edge the fork's fixed confidence (pin 4fdda779). One row per method and case: the value, how it was resolved, the
//! fork file:line it comes from and the Rust site that writes it, with the smallest project that reaches the case.
//! Most rows are indexed into a real store and resolved (`support::store_index`; the framework fixtures for a
//! framework row; `support::synth_index` for an Objective-C row). The rest run a `MemoryContext` through
//! `ReferenceResolver`, as each area file's `found` says:
//! - hand-made nodes and references: the Erlang rows, the CFML component (`.cfc`) rows, and the exact-name,
//!   qualified-name, ArkUI and other-supertype rows of `names`, plus the C++ constructor and sole C tail rows of `receivers`;
//! - the Pascal grammar's extraction: the Pascal (`.pas`) rows.
//! In every case the edges of the row's strategy from the row's file to its target must carry exactly the row's value
//! (`check`).
//! Every row is run; the misses are reported together, one line each.
//!
//! Fork paths: IR = src/resolution/import-resolver.ts, NM = src/resolution/name-matcher.ts, IX =
//! src/resolution/index.ts, `fw/` = src/resolution/frameworks/.
//! Rust paths: `r/` = crates/resolve/src/, `rb/` = crates/resolve-base/src/import_resolver/.

mod check;
mod edges_to;
mod row;
mod store_found;

pub(crate) mod frameworks;
pub(crate) mod function_refs;
pub(crate) mod go;
pub(crate) mod imports;
pub(crate) mod names;
pub(crate) mod pascal_vbnet_swift;
pub(crate) mod receivers;
pub(crate) mod rust;

pub use check::check;
pub use edges_to::edges_to;
pub use row::Row;
pub use store_found::store_found;
