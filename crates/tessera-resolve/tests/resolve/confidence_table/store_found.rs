//! `store_found`: a row's edges through a store run of its files.

use super::edges_to::edges_to;
use super::row::Row;
use crate::support::store_index::store_index;

/// A row's edges through a store run of its files.
pub fn store_found(row: &Row) -> Vec<(f64, String)> {
    edges_to(&store_index(row.files, row.imports, 10_000), row.from, row.target)
}
