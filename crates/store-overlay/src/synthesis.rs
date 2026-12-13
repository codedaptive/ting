use crate::LayeredStore;
use persistence_kit::StoragePredicate;
use persistence_kit::TypedValue;
use shared::Edge;
use shared::{Language, Node, NodeKind};
use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::collections::HashSet;
use store_kit::StoreError;
use store_overrides::hide_base_edge;
use store_shadow::ShadowedReads;
use store_synthesis::is_synthesized;
use store_graph_adapter::native::SynthesisWrites;
use store_graph_adapter::native::{TopLevelSignatureNodes, TopLevelSignatureReads};
use store_types::BatchReport;
use store_types::EdgeKey;
use store_types::SynthesisReplaceReport;
use store_writes::delete_edge_rows_by_key;
use store_writes::insert_edges;

/// One overlay transaction answering what `Store::replace_synthesized_edges` answers on a single index holding the
/// merged view. Every synthesized edge the base shows (`made_by_synthesis` over its `edges_of_kind`) is
/// hidden by an `edge_overrides` row and the overlay's own are deleted: `removed_edges` counts the synthesized edges
/// the merged view showed. A new edge whose key a remaining base edge shows is a duplicate, as is one the overlay
/// already holds (`insert_edges`); the rest go into the overlay. `synthesis_inputs` is rewritten with the distinct
/// `input_files` the overlay holds as files: its foreign key to the overlay's `files` cannot name a base file, so
/// `inputs` counts the distinct input files the merged view holds while the overlay records only its own. Writes
/// do not check the pin (`write_shadow`).
impl SynthesisWrites for LayeredStore {
    fn replace_synthesized_edges(
        &self,
        edges: &[Edge],
        input_files: &[&str],
    ) -> Result<SynthesisReplaceReport, StoreError> {
        let shadow = self.stack.write_shadow()?;
        let base: Vec<Edge> =
            self.stack.base.edges_of_kind(&[])?.into_iter().filter(|edge| !shadow.hides_edge(edge)).collect();
        let shown: HashSet<EdgeKey> = base.iter().map(EdgeKey::from).collect();
        let (synthesized, kept): (Vec<&Edge>, Vec<&Edge>) = base.iter().partition(|edge| made_by_synthesis(edge));
        let kept: HashSet<EdgeKey> = kept.into_iter().map(EdgeKey::from).collect();
        let own: Vec<EdgeKey> = self
            .stack
            .overlay
            .edges_of_kind(&[])?
            .iter()
            .filter(|edge| made_by_synthesis(edge))
            .map(EdgeKey::from)
            .collect();
        let removed_edges = synthesized.len() + own.iter().filter(|key| !shown.contains(key)).count();
        let (held, fresh): (Vec<&Edge>, Vec<&Edge>) =
            edges.iter().partition(|edge| kept.contains(&EdgeKey::from(*edge)));
        let fresh: Vec<Edge> = fresh.into_iter().cloned().collect();
        let (inputs, recorded) = merged_inputs(self, &shadow, input_files)?;
        store_handle::database(&self.stack.overlay).write_transaction(|rows| {
            for edge in &synthesized {
                hide_base_edge(rows, &EdgeKey::from(*edge))?;
            }
            delete_edge_rows_by_key(rows, &own)?;
            let mut written = BatchReport::default();
            insert_edges(rows, &fresh, &mut written)?;
            rows.delete("synthesis_inputs", &StoragePredicate::IsTrue).map_err(StoreError::Kit)?;
            for path in &recorded {
                let values = BTreeMap::from([("file_path".to_string(), TypedValue::Text((*path).to_string()))]);
                rows.insert("synthesis_inputs", values).map_err(StoreError::Kit)?;
            }
            Ok(SynthesisReplaceReport {
                removed_edges,
                inserted_edges: written.edges,
                duplicate_edges: written.duplicate_edges + held.len(),
                inputs,
            })
        })
    }
}

/// Of the distinct `input_files`, how many the merged view holds as files, and those the overlay holds (a shadowed
/// path answers from the overlay alone, as `file_by_path` does).
fn merged_inputs<'a>(
    layer: &LayeredStore,
    shadow: &ShadowedReads,
    input_files: &[&'a str],
) -> Result<(usize, Vec<&'a str>), StoreError> {
    let mut inputs = 0;
    let mut recorded = Vec::new();
    for path in input_files.iter().copied().collect::<BTreeSet<&str>>() {
        if shadow.hides_path(path) {
            if layer.stack.overlay.file_by_path(path)?.is_some() {
                inputs += 1;
                recorded.push(path);
            }
        } else if layer.stack.base.file_by_path(path)?.is_some() {
            inputs += 1;
        }
    }
    Ok((inputs, recorded))
}

/// Whether `edge` is one synthesis made: its metadata, written back as the JSON text the edges table stores, passes
/// `is_synthesized`, the test `Store::replace_synthesized_edges` applies. An edge with no metadata never does.
fn made_by_synthesis(edge: &Edge) -> bool {
    edge.metadata
        .as_ref()
        .and_then(|metadata| serde_json::to_string(metadata).ok())
        .is_some_and(|text| is_synthesized(&text))
}

/// The pin check (`shadowed_reads`), then the base's nodes whose row the overlay hides
/// (`ShadowedReads::hides_node_row`) dropped, the overlay's added, and the whole sorted by kind text, file path,
/// start line and id (stable, so ties keep base rows first).
impl TopLevelSignatureNodes for LayeredStore {
    fn top_level_signature_nodes(
        &self,
        kinds: &[NodeKind],
        languages: &[Language],
        names: &[&str],
    ) -> Result<Vec<Node>, StoreError> {
        let shadow = self.stack.shadowed_reads()?;
        let base = self.stack.base.top_level_signature_nodes(kinds, languages, names)?;
        let mut nodes: Vec<Node> = base.into_iter().filter(|node| !shadow.hides_node_row(&node.id)).collect();
        nodes.extend(self.stack.overlay.top_level_signature_nodes(kinds, languages, names)?);
        Ok(by_kind_file_line_id(nodes))
    }
}

/// The signatures of the nodes `TopLevelSignatureNodes for LayeredStore` answers, in its order.
impl TopLevelSignatureReads for LayeredStore {
    fn top_level_signatures_mentioning(
        &self,
        kinds: &[NodeKind],
        languages: &[Language],
        names: &[&str],
    ) -> Result<Vec<String>, StoreError> {
        let nodes = self.top_level_signature_nodes(kinds, languages, names)?;
        Ok(nodes.into_iter().filter_map(|node| node.signature).collect())
    }
}

/// `nodes` in kind text, file path, start line, id order, byte-wise as SQLite's BINARY collation sorts each layer.
fn by_kind_file_line_id(mut nodes: Vec<Node>) -> Vec<Node> {
    nodes.sort_by(|a, b| {
        (a.kind.as_str(), &a.file_path, a.start_line, &a.id).cmp(&(b.kind.as_str(), &b.file_path, b.start_line, &b.id))
    });
    nodes
}
