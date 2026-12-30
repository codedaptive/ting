//! The navigation commands (`node`, `files`, `callers`, `callees`, `impact`, `query`) through the binary:
//! `support` is the harness and fixture, `listing`, `graph` and `query` the end-to-end cases.

mod graph;
mod listing;
mod query;
pub(crate) mod support;
