use crate::Store;

impl Store {
    pub fn is_layered(&self) -> bool {
        self.layer.is_some()
    }
}
