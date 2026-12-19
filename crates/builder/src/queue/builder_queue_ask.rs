use super::BuilderQueue;

impl BuilderQueue {
    pub fn ask(&mut self, root: &str, folder: Option<&str>) {
        *self.asking.entry((root.to_owned(), folder.map(str::to_owned))).or_default() += 1;
        self.order_asked();
    }
}
