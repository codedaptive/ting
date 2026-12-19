use super::StoreContext;

impl StoreContext<'_> {
    pub(super) fn stored_all_files(&self) -> Vec<String> {
        self.method("get_all_files", || {
            self.remembered_files("get_all_files", |files| files.0.clone()).unwrap_or_else(|| {
                let files = self.keep(self.read("all_files", || self.store.all_files()));
                files.into_iter().map(|f| f.path).collect()
            })
        })
    }
}
