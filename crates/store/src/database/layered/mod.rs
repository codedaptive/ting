//! The layered read and write API: the traits a reader reads the index through and a writer writes it through, and
//! `Store`'s single-layer impls.

mod catalog_reads;
mod count_reads;
mod edge_reads;
mod edge_writes;
mod file_reads;
mod file_writes;
mod index_layer;
mod index_read;
mod index_write;
mod layer_id;
mod metadata_writes;
mod node_reads;
mod qualified_name_prefix_reads;
mod reference_reads;
mod reference_writes;
mod segment_vocab_reads;
mod stats_reads;
mod store_catalog_reads;
mod store_count_reads;
mod store_edge_reads;
mod store_edge_writes;
mod store_file_reads;
mod store_file_writes;
mod store_index_layer;
mod store_metadata_writes;
mod store_node_reads;
mod store_qualified_name_prefix_reads;
mod store_reference_reads;
mod store_reference_writes;
mod store_segment_vocab_reads;
mod store_stats_reads;
mod store_synthesis_writes;
mod store_sync_reads;
mod store_top_level_signature_reads;
mod synthesis_writes;
mod sync_reads;
mod top_level_signature_reads;
pub use catalog_reads::CatalogReads;
pub use count_reads::CountReads;
pub use edge_reads::EdgeReads;
pub use edge_writes::EdgeWrites;
pub use file_reads::FileReads;
pub use file_writes::FileWrites;
pub use index_layer::IndexLayer;
pub use index_read::IndexRead;
pub use index_write::IndexWrite;
pub use layer_id::LayerId;
pub use metadata_writes::MetadataWrites;
pub use node_reads::NodeReads;
pub use qualified_name_prefix_reads::QualifiedNamePrefixReads;
pub use reference_reads::ReferenceReads;
pub use reference_writes::ReferenceWrites;
pub use segment_vocab_reads::SegmentVocabReads;
pub use stats_reads::StatsReads;
pub use synthesis_writes::SynthesisWrites;
pub use sync_reads::SyncReads;
pub use top_level_signature_reads::TopLevelSignatureReads;

#[cfg(test)]
mod index_read_tests;
#[cfg(test)]
mod index_write_tests;
#[cfg(test)]
mod layer_id_tests;
#[cfg(test)]
mod node_reads_tests;
#[cfg(test)]
mod store_catalog_reads_tests;
#[cfg(test)]
mod store_count_reads_tests;
#[cfg(test)]
mod store_edge_reads_tests;
#[cfg(test)]
mod store_edge_writes_tests;
#[cfg(test)]
mod store_file_reads_tests;
#[cfg(test)]
mod store_file_writes_tests;
#[cfg(test)]
mod store_index_layer_tests;
#[cfg(test)]
mod store_metadata_writes_tests;
#[cfg(test)]
mod store_node_reads_tests;
#[cfg(test)]
mod store_reference_reads_tests;
#[cfg(test)]
mod store_reference_writes_tests;
#[cfg(test)]
mod store_segment_vocab_reads_tests;
#[cfg(test)]
mod store_stats_reads_tests;
#[cfg(test)]
mod store_synthesis_writes_tests;
#[cfg(test)]
mod store_sync_reads_tests;
#[cfg(test)]
mod store_top_level_signature_reads_tests;
