//! Eight fork 4fdda779 Objective-C cases, real extract -> store -> resolve.
//! Six mapped cases adapt resolve's d1648519 draft, with explore (:144) and incremental sync (:176)
//! from objc-member-type-refs.test.ts. Assertions outside the requested cases remain unspecified.

mod explore;
mod incremental;
mod ported;

#[rustfmt::skip]
#[path = "../../tools/indexed_repo.rs"]
mod indexed_repo;
