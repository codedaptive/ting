use super::BuilderQueue;

impl BuilderQueue {
    pub fn stop_asking(&mut self, root: &str, folder: Option<&str>) {
        let key = (root.to_owned(), folder.map(str::to_owned));
        let Some(count) = self.asking.get_mut(&key) else { return };
        *count = count.saturating_sub(1);
        if *count == 0 {
            self.asking.remove(&key);
        }
    }
}
