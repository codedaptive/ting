//! Integration tests for Python module imports, Python member-function refs, Express/chi routes and COBOL/VB.NET
//! extraction.
//! These join real discovery/extraction, resolution, index/sync and store; every test proves an outcome, not a speed.

pub(crate) mod cobol_context_reads;
pub(crate) mod cobol_copybook_cics;
pub(crate) mod cobol_sequence;
pub(crate) mod fixture;
pub(crate) mod framework_routes;
pub(crate) mod python_imports;
pub(crate) mod python_members;
pub(crate) mod vbnet_edges;
pub(crate) mod vbnet_negatives;
