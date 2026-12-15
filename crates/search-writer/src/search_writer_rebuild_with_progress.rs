//! `SearchWriter::rebuild_with_progress`.

use super::batch_op::unique_nodes;
use super::build_base::{build_base, PROGRESS_PULSE_EVERY};
use super::search_writer::SearchWriter;
use super::write_base_tables::write_base_tables;
use ::shared_model::Node;
use ::store_location::remove_database_files;
use ::graph_data::node_search_tokens;
use search_sidecar::base_path;
use search_sidecar::delta_path;
use search_sidecar::read_search_meta;
use search_sidecar::remove_base_files;

impl SearchWriter {
    /// Replace the whole corpus with `nodes`, every node the store holds (after a full index). In order: a new base
    /// tier file for the next generation (`build_base`, shards merged into a Kit store); the sidecar's document rows
    /// and live corpus totals pointed at it in one transaction
    /// (`write_base_tables`), which is the moment readers switch; the delta tier emptied when there is one (a writer
    /// that never committed and finds no delta file beside the sidecar has nothing to empty and creates none); older
    /// base files deleted.
    /// A crash between two steps leaves a sidecar readers still read correctly: until the tables switch they use the
    /// old base, and after it they drop delta postings no live row names. A batch left open is dropped first.
    ///
    /// `progress` is called from the work itself, so a caller can show liveness: as each
    /// `PROGRESS_PULSE_EVERY`-th node is reached while tokenizing, inside `build_base` and `write_base_tables`, and
    /// after the base is built, after the tables are written, and after the delta step (whether or not there was a delta
    /// to empty).
    pub fn rebuild_with_progress(
        &mut self,
        nodes: &[Node],
        progress: &mut dyn FnMut(),
    ) -> Result<(), String> {
        self.abort_batch();
        let sidecar = self.sidecar.clone();
        let handles = self.handles()?;
        let old = read_search_meta(handles.rows.as_ref())?.unwrap_or_default();
        let generation = old.base_generation + 1;
        let docs: Vec<(&str, &str, Vec<String>)> = unique_nodes(nodes)
            .into_iter()
            .enumerate()
            .map(|(index, node)| {
                if (index + 1) % PROGRESS_PULSE_EVERY == 0 {
                    progress();
                }
                (
                    node.id.as_str(),
                    node.file_path.as_str(),
                    node_search_tokens(node),
                )
            })
            .collect();
        let base = base_path(&sidecar, generation);
        build_base(&base, &docs, progress)?;
        progress();
        if let Err(err) =
            write_base_tables(handles.storage.as_ref(), &docs, generation, old, progress)
        {
            // A failed commit may leave the connection's transaction state unknown; closing the connections ends
            // whatever it left, and the next call opens them again.
            self.handles = None;
            let _ = remove_database_files(&base);
            return Err(err);
        }
        progress();
        if let Some(handles) = self
            .handles
            .as_mut()
            .filter(|handles| handles.delta.is_some() || delta_path(&sidecar).exists())
        {
            handles
                .open_delta(&sidecar)?
                .store
                .clear_all()
                .map_err(|err| format!("search sidecar: emptying the delta tier: {err}"))?;
        }
        progress();
        remove_base_files(&sidecar, Some(generation));
        Ok(())
    }

    /// `rebuild_with_progress` with no progress callback.
    pub fn rebuild(&mut self, nodes: &[Node]) -> Result<(), String> {
        self.rebuild_with_progress(nodes, &mut || {})
    }
}
