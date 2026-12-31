//! Rows: the mapping between the `::shared` types and the column values of the store's tables, with the
//! fork's conventions (`src/db/queries.ts`). A boolean is stored as 1 or 0 and read back as "is 1". An absent
//! optional is NULL, except an edge's line or column, stored as `ABSENT_COORDINATE`. A list or object is stored as
//! compact JSON text and read back as `None` when the text is empty or does not parse to the field's shape.
//! `storage_values` converts to PersistenceKit's values; `KitRow` and `sql_row` convert from them.

mod absent_coordinate;
mod catalog_node_from_row;
mod column_source;
mod edge_from_row;
mod edge_to_columns;
mod file_record_from_row;
mod file_record_to_columns;
mod health_file_from_row;
mod kit_row;
mod node_from_row;
mod node_to_columns;
pub(crate) mod read;
mod row_error;
mod sql_row;
mod sql_value;
mod storage_values;
mod typed_value;
mod unresolved_reference_from_row;
mod unresolved_reference_to_columns;
mod write;
pub use absent_coordinate::ABSENT_COORDINATE;
pub use catalog_node_from_row::catalog_node_from_row;
pub use column_source::ColumnSource;
pub use edge_from_row::edge_from_row;
pub use edge_to_columns::edge_to_columns;
pub use file_record_from_row::file_record_from_row;
pub use file_record_to_columns::file_record_to_columns;
pub(crate) use health_file_from_row::health_file_from_row;
pub use kit_row::KitRow;
pub use node_from_row::node_from_row;
pub use node_to_columns::node_to_columns;
pub use row_error::RowError;
pub use sql_row::sql_row;
pub use sql_value::SqlValue;
pub use storage_values::storage_values;
pub use typed_value::typed_value;
pub use unresolved_reference_from_row::unresolved_reference_from_row;
pub use unresolved_reference_to_columns::unresolved_reference_to_columns;
#[cfg(test)]
mod catalog_node_from_row_tests;
#[cfg(test)]
mod column_source_tests;
#[cfg(test)]
mod edge_from_row_tests;
#[cfg(test)]
mod edge_to_columns_tests;
#[cfg(test)]
mod file_record_from_row_tests;
#[cfg(test)]
mod file_record_to_columns_tests;
#[cfg(test)]
mod kit_row_tests;
#[cfg(test)]
mod node_from_row_tests;
#[cfg(test)]
mod node_to_columns_tests;
#[cfg(test)]
mod row_error_tests;
#[cfg(test)]
mod sql_row_tests;
#[cfg(test)]
mod sql_value_tests;
#[cfg(test)]
mod storage_values_tests;
#[cfg(test)]
mod typed_value_tests;
#[cfg(test)]
mod unresolved_reference_from_row_tests;
#[cfg(test)]
mod unresolved_reference_to_columns_tests;
