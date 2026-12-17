//! `read_status_facts`: the graph statistics `status` prints, read from the index.

use super::status_facts::StatusFacts;
use graph_api::{CountReads, IndexLayer};
use graph_data::GraphError;

/// Returns `facts` with the graph statistics read from `reader`: the file, node, edge and pending-reference counts,
/// the last index time, the node counts by kind and file counts by language (`as_str()` names, in name order), and
/// the parsed-file counts of the languages expected to yield symbols (`extract_base::parsed_by_language`), in the
/// reader's order. Every other field passes through unchanged. A reader error is returned as is.
pub fn read_status_facts<R: CountReads + IndexLayer + ?Sized>(
    reader: &R,
    facts: StatusFacts,
) -> Result<StatusFacts, GraphError> {
    let counts = reader.counts()?;
    let mut nodes_by_kind: Vec<(String, usize)> = reader
        .node_kind_counts()?
        .into_iter()
        .map(|(kind, n)| (kind.as_str().to_string(), n))
        .collect();
    nodes_by_kind.sort();
    let mut files_by_language: Vec<(String, usize)> = reader
        .file_language_counts()?
        .into_iter()
        .map(|(language, n)| (language.as_str().to_string(), n))
        .collect();
    files_by_language.sort();
    let parsed_by_language = ::extract_base_records::parsed_by_language(reader.parsed_file_counts()?);
    Ok(StatusFacts {
        files: counts.files,
        nodes: counts.nodes,
        edges: counts.edges,
        pending_refs: counts.pending_references,
        last_indexed_ms: reader.last_indexed_at()?,
        nodes_by_kind,
        files_by_language,
        parsed_by_language,
        ..facts
    })
}
