use crate::discover::UniquePaths;

impl UniquePaths {
    pub(in crate::discover) fn insert(&mut self, path: String) {
        if self.held.insert(path.clone()) {
            self.order.push(path);
        }
    }
}
