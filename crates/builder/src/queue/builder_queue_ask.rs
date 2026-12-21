use super::BuilderQueue;

impl BuilderQueue {
    pub fn ask(&mut self, root: &str, folder: Option<&str>) {
        self.asked.extend(
            self.waiting
                .iter()
                .filter(|job| job.root == root && job.folder.as_deref() == folder)
                .map(|job| job.id.clone()),
        );
        self.order_asked();
    }
}
