//! The store's format: its tables, indexes and migrations as a PersistenceKit `SchemaDeclaration`, the kit id its
//! version is recorded under, that version, the `project_metadata` keys and values that mark a store file's
//! layer kind and its pin, and the keys of an index's state: its write count, its incomplete mark, its copied-in
//! mark and the version-control revision it records.
mod bulk;
pub use bulk::*;
mod counts;
use counts::*;
mod metadata;
pub use metadata::*;
mod migrations;
use migrations::*;
mod ordinal;
use ordinal::*;
mod overrides;
pub use overrides::*;
mod search;
use search::*;
mod store_indices;
use store_indices::*;
pub mod store_schema;
pub use store_schema::*;
mod synthesis;
use synthesis::*;
mod tables;
use tables::*;
