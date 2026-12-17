use std::collections::BTreeMap;
use graph_data::{GraphError, StoreBatch};
use graph_api::{FileWrites, MetadataWrites, SyncReads};
use graph_memory::MemoryGraph;
use tool_support_folder::{stored_not_indexed_counts, NotIndexedCounts};

#[derive(Default)]
struct Records {
    failed_parse: usize,
    no_extractor: BTreeMap<String, usize>,
    fallback_only: BTreeMap<String, usize>,
    metadata: BTreeMap<String, String>,
}

impl Records {
    fn seed(self) -> MemoryGraph {
        let graph = MemoryGraph::default();
        let mut files: Vec<_> = (0..self.failed_parse)
            .map(|i| crate::issue(&format!("broken-{i}.rs"), "parse_error")).collect();
        for (code, counts) in [("no_extractor", self.no_extractor), ("fallback_only", self.fallback_only)] {
            for (extension, count) in counts {
                for i in 0..count {
                    files.push(crate::issue(&format!("{code}-{i}.{extension}"), code));
                }
            }
        }
        graph.write_batch(&StoreBatch { files: &files, ..Default::default() }).unwrap();
        for (key, value) in self.metadata {
            graph.set_metadata(&key, &value, 1).unwrap();
        }
        graph
    }
}

fn map(pairs: &[(&str, usize)]) -> BTreeMap<String, usize> {
    pairs.iter().map(|(key, count)| (key.to_string(), *count)).collect()
}

fn metadata(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    pairs.iter().map(|(key, value)| (key.to_string(), value.to_string())).collect()
}

#[path = "stored_not_indexed_counts_source.rs"]
mod source;
