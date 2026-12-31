//! The store crate's validation tests, run in release by `GROUP=validation` or
//! `DIR=crates/store/tests/validation`: the size measurement (`measurement`) and the search-terms measurement
//! (`search_terms_measurement`). All are `#[ignore]`d and run on request, one at a time, so their timings do not
//! overlap.

mod measure_support;
mod measurement;
mod search_terms_measurement;
mod stacked_status_measurement;

// Shared with tests/store; the measurements use only `node` and `file`.
#[allow(dead_code)]
#[path = "../store/rows.rs"]
mod rows;
// Shared with tests/store; the measurements use only `TempDir::new` and `TempDir::index`.
#[allow(dead_code)]
#[path = "../store/temp_dir.rs"]
mod temp_dir;
