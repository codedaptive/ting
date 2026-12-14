//! Read the index counts, build stamps and pending changes.

mod read_status_changes;
mod read_status_facts;
mod read_status_facts_with_measure;
mod status_facts;
pub use read_status_facts::read_status_facts;
pub use status_facts::StatusFacts;
pub use read_status_facts_with_measure::read_status_facts_with_measure;
