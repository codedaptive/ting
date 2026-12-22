mod bump_counters_sql;
mod content_epoch_sql;
mod cold_shard_ddl;
mod merge_cold_shard;
mod write_cold_edges;
mod write_cold_files;
mod write_cold_nodes;
mod write_cold_references;

pub(in crate::database) use write_cold_edges::write_cold_edges;
pub(in crate::database) use write_cold_files::write_cold_files;
pub(in crate::database) use write_cold_nodes::write_cold_nodes;
pub(in crate::database) use write_cold_references::write_cold_references;

const COLD_SHARD_CHUNK: usize = 32_768;

#[cfg(test)]
mod bump_counters_sql_tests;
#[cfg(test)]
mod content_epoch_sql_tests;
#[cfg(test)]
mod cold_shard_ddl_tests;
#[cfg(test)]
mod merge_cold_shard_tests;
#[cfg(test)]
mod write_cold_edges_tests;
#[cfg(test)]
mod write_cold_files_tests;
#[cfg(test)]
mod write_cold_nodes_tests;
#[cfg(test)]
mod write_cold_references_tests;
