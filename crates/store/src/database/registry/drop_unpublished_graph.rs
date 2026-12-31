use super::drop_unpublished_rows::drop_unpublished_rows;
use super::Registry;
use crate::StoreError;

impl Registry {
    pub fn drop_unpublished_graph(&self, graph_id: i64) -> Result<(), StoreError> {
        self.transaction(|rows| drop_unpublished_rows(rows, graph_id).map(|_| ()))
    }
}
