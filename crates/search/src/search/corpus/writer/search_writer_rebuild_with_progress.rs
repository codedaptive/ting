use super::search_writer::SearchWriter;
use super::unique_nodes::unique_nodes;
use super::write_base_tables::write_base_tables;
use ::shared::Node;
use ::store::location::{remove_database_files, search_base_path, search_delta_path};
use ::store::node_search_tokens;
use crate::search::corpus::build_base::{build_base, PROGRESS_PULSE_EVERY};
use crate::search::corpus::read_search_meta::read_search_meta;
use crate::search::corpus::remove_base_files::remove_base_files;

impl SearchWriter {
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
        let base = search_base_path(&sidecar, generation);
        build_base(&base, &docs, progress)?;
        progress();
        if let Err(err) =
            write_base_tables(handles.storage.as_ref(), &docs, generation, old, progress)
        {
            self.handles = None;
            let _ = remove_database_files(&base);
            return Err(err);
        }
        progress();
        if let Some(handles) = self
            .handles
            .as_mut()
            .filter(|handles| handles.delta.is_some() || search_delta_path(&sidecar).exists())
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
}
