use super::discard_graph_rows::discard_graph_rows;
use super::remove_preparing_files::remove_preparing_files;
use super::Registry;
use crate::StoreError;

impl Registry {
    pub fn discard_unpublished_graph(
        &self,
        graph_id: i64,
        own_job: Option<i64>,
    ) -> Result<(), StoreError> {
        self.transaction(|rows| discard_graph_rows(rows, graph_id, own_job))?;
        remove_preparing_files(&self.state_dir, graph_id)
    }
}
