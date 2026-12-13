//! Values shared between graph readers and writers.
mod batch;
mod catalog;
mod error;
pub mod health;
mod keys;
mod query;
mod reports;
mod results;
pub use batch::*;
pub use catalog::CatalogNode;
pub use error::GraphError;
pub use keys::{ReferenceKey, StoreBatch};
pub use query::{EdgeKey, NameSubstringMatch, NameSubstringOptions};
pub use reports::*;
pub use results::*;

/// The path identifying one layer of an index.
pub type LayerId = std::path::PathBuf;
