use super::BuilderQueue;

impl BuilderQueue {
    pub(crate) fn set_layer_jobs(&mut self, n: usize) {
        self.layer_jobs = n;
    }
}
