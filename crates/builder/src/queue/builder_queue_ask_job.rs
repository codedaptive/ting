use super::BuilderQueue;

impl BuilderQueue {
    pub fn ask_job(&mut self, id: &str) {
        if self.waiting.iter().any(|job| job.id == id) {
            self.asked.insert(id.to_owned());
            self.order_asked();
        }
    }
}
