//! Rows: the mapping between the `shared_model` types and the column values of the store's tables, with the
//! fork's conventions (`src/db/queries.ts`). A boolean is stored as 1 or 0 and read back as "is 1". An absent
//! optional is NULL, except an edge's line or column, stored as `ABSENT_COORDINATE`. A list or object is stored as
//! compact JSON text and read back as `None` when the text is empty or does not parse to the field's shape.
//! `storage_values` converts to PersistenceKit's values; `KitRow` and `sql_row` convert from them.

mod catalog_node;
mod column_source;
mod edge_from_row;
mod edge_to_columns;
mod file_record_from_row;
mod file_record_to_columns;
mod kit_row;
mod node_from_row;
mod node_to_columns;
mod optional;
mod read;
mod row_error;
mod sql_value;
mod storage_values;
mod unresolved_reference_from_row;
mod unresolved_reference_to_columns;
mod write;

pub use catalog_node::catalog_node_from_row;
pub use graph_data::CatalogNode;
pub use column_source::ColumnSource;
pub use edge_from_row::edge_from_row;
pub use edge_to_columns::{edge_to_columns, ABSENT_COORDINATE};
pub use file_record_from_row::file_record_from_row;
pub use file_record_to_columns::file_record_to_columns;
pub use kit_row::{sql_row, KitRow};
pub use node_from_row::node_from_row;
pub use node_to_columns::node_to_columns;
pub use row_error::RowError;
pub use sql_value::SqlValue;
pub use storage_values::storage_values;
pub use unresolved_reference_from_row::unresolved_reference_from_row;
pub use unresolved_reference_to_columns::unresolved_reference_to_columns;
