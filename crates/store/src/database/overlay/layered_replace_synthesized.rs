use std::collections::{BTreeSet, HashMap, HashSet};

use persistence_kit::TypedValue;
use ::shared::Edge;

use super::visible_base_edge_keys::visible_base_edge_keys;
use crate::database::base::store::Store;
use super::layered_store::LayeredStore;
use super::override_rows::OverrideRows;
use super::shadowed_reads::ShadowedReads;
use crate::database::base::store_error::StoreError;
use crate::database::keys::EdgeKey;
use crate::database::layered::EdgeReads;
use crate::database::synthesis::is_synthesized::is_synthesized;
use crate::database::synthesis::SynthesisReplaceReport;
use crate::database::writes::batch_report::BatchReport;
use crate::database::writes::delete_edge_rows_by_key::delete_edge_rows_by_key;
use crate::database::writes::insert_edges::insert_edges;

impl LayeredStore {
    pub(in crate::database) fn layered_replace_synthesized(
        &self,
        scope: Option<&[&str]>,
        edges: &[Edge],
        input_files: &[&str],
    ) -> Result<SynthesisReplaceReport, StoreError> {
        let shadow = self.write_shadow()?;
        let (base, overlay) = match scope {
            Some(paths) => self.endpoint_edges(paths)?,
            None => (self.base.edges_of_kind(&[])?, self.overlay.edges_of_kind(&[])?),
        };
        let mut shown = HashMap::new();
        let mut synthesized = HashSet::new();
        let mut overridden = HashSet::new();
        for edge in base {
            let below = EdgeKey::from(&edge);
            if shadow.hides_edge(&edge) {
                if made_by_synthesis(&edge) && shadow.edge_overrides.contains(&below) {
                    overridden.insert(below);
                }
                continue;
            }
            if made_by_synthesis(&edge) {
                synthesized.insert(below.clone());
            }
            shown.insert(EdgeKey::from(&shadow.shown_edge(edge)), below);
        }
        let own: Vec<EdgeKey> = overlay.iter().filter(|edge| made_by_synthesis(edge))
            .map(EdgeKey::from).collect();
        let removed_edges = synthesized.len() + own.iter().filter(|key| !shown.contains_key(key)).count();
        let mut kept = match scope {
            Some(_) => visible_base_edge_keys(
                self.base.as_ref(), &shadow, edges.iter().map(|edge| edge.source.as_str()),
            )?,
            None => shown,
        };
        kept.retain(|_, below| !synthesized.contains(below));
        let fresh: Vec<Edge> = edges.iter().filter(|edge| !kept.contains_key(&EdgeKey::from(*edge)))
            .cloned().collect();
        let (inputs, recorded) = merged_inputs(self, &shadow, input_files)?;
        drop(shadow);
        self.write_patching_shadow(Default::default(), Default::default(), |rows, _| {
            for key in synthesized.iter().chain(&overridden) {
                OverrideRows::edge(key).hide_by_synthesis(rows)?;
            }
            delete_edge_rows_by_key(rows, &own)?;
            let mut written = BatchReport::default();
            insert_edges(rows, &fresh, &mut written)?;
            Store::replace_synthesis_inputs(rows, scope, recorded.iter().map(|path| {
                TypedValue::Text((*path).to_string())
            }))?;
            Ok(SynthesisReplaceReport {
                removed_edges,
                inserted_edges: written.edges,
                duplicate_edges: written.duplicate_edges + (edges.len() - fresh.len()),
                inputs,
            })
        })
    }

    fn endpoint_edges(&self, paths: &[&str]) -> Result<(Vec<Edge>, Vec<Edge>), StoreError> {
        let mut ids = Vec::new();
        for path in paths {
            ids.extend(self.overlay.nodes_by_file(path)?.into_iter().map(|node| node.id));
            ids.extend(self.base.nodes_by_file(path)?.into_iter().map(|node| node.id));
        }
        let ids: Vec<&str> = ids.iter().map(String::as_str).collect();
        Ok((incident(self.base.as_ref(), &ids)?, incident(&self.overlay, &ids)?))
    }
}

fn incident(store: &(impl EdgeReads + ?Sized), ids: &[&str]) -> Result<Vec<Edge>, StoreError> {
    let mut edges = store.edges_out_of(ids, &[])?;
    edges.extend(store.edges_into(ids, &[])?);
    let mut seen = HashSet::new();
    edges.retain(|edge| seen.insert(EdgeKey::from(edge)));
    Ok(edges)
}

fn merged_inputs<'a>(
    layer: &LayeredStore,
    shadow: &ShadowedReads,
    input_files: &[&'a str],
) -> Result<(usize, Vec<&'a str>), StoreError> {
    let mut inputs = 0;
    let mut recorded = Vec::new();
    for path in input_files.iter().copied().collect::<BTreeSet<&str>>() {
        if shadow.hides_path(path) {
            if layer.overlay.file_by_path(path)?.is_some() {
                inputs += 1;
                recorded.push(path);
            }
        } else if layer.base.file_by_path(path)?.is_some() {
            inputs += 1;
        }
    }
    Ok((inputs, recorded))
}

fn made_by_synthesis(edge: &Edge) -> bool {
    edge.metadata.as_ref().and_then(|metadata| serde_json::to_string(metadata).ok()).is_some_and(|text| is_synthesized(&text))
}
