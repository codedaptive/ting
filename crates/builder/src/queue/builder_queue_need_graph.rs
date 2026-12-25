use super::{BuilderQueue, GraphKey};

impl BuilderQueue {
    pub fn need_graph(&mut self, layer_job: &str, key: GraphKey) {
        self.graph_needs.insert(layer_job.to_owned(), key);
        self.order_asked();
    }

    pub fn drop_graph_need(&mut self, layer_job: &str) {
        self.graph_needs.remove(layer_job);
    }
}
