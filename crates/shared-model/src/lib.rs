//! The graph records and extraction results shared by the index and its readers.

#[macro_use]
mod string_enum;
mod edge;
mod edge_kind;
mod extraction_error;
mod extraction_result;
mod file_level_languages;
mod file_record;
mod implicit_record_accessor_doc;
mod index_health;
pub mod language;
mod missing_symbols;
mod node;
pub mod node_kind;
mod provenance;
mod reference_kind;
mod severity;
mod unresolved_reference;
mod visibility;
pub use edge::Edge;
pub use edge_kind::EdgeKind;
pub use extraction_error::ExtractionError;
pub use extraction_result::ExtractionResult;
pub use file_level_languages::FILE_LEVEL_LANGUAGES;
pub use file_record::FileRecord;
pub use implicit_record_accessor_doc::IMPLICIT_RECORD_ACCESSOR_DOC;
pub use index_health::IndexHealth;
pub use language::Language;
pub use missing_symbols::{missing_symbols, MissingSymbols};
pub use node::Node;
pub use node_kind::NodeKind;
pub use provenance::Provenance;
pub use reference_kind::ReferenceKind;
pub use severity::Severity;
pub use unresolved_reference::UnresolvedReference;
pub use visibility::Visibility;

mod parsed_config;
mod scan_config;
mod scan_config_default;
pub use parsed_config::ParsedConfig;
pub use scan_config::ScanConfig;

/// Folder used when no valid index directory is configured.
pub const DEFAULT_INDEX_FOLDER: &str = ".ccting";

pub mod facts;
#[cfg(feature = "test-support")]
#[path = "../tests/fixtures/mod.rs"]
pub mod fixtures;
