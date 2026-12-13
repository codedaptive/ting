//! Eight fork 4fdda779 Objective-C cases, real extract -> store -> resolve.
//! Six mapped cases adapt resolve's d1648519 draft, with explore (:144) and incremental sync (:176)
//! from objc-member-type-refs.test.ts. Assertions outside the requested cases remain unspecified.

mod explore;
mod incremental;
pub(crate) mod ported;

use crate::support::indexed_repo;
