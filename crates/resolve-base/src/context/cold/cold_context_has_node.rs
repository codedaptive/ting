use super::ColdContext;
impl ColdContext {
    pub fn has_node(&self, id: &str) -> bool {
        self.nodes.nodes_by_id.contains_key(id)
    }
}
