//! Walk inbound file edges and report affected tests.

mod affected_completeness;
mod affected_filter_matcher;
mod affected_report;
mod affected_walk;
mod collect_affected_tests;
mod inbound_file_edges;
mod print_affected;

pub use affected_report::affected_report;
