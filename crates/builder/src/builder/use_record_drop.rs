use super::use_record::UseRecord;

impl Drop for UseRecord<'_> {
    fn drop(&mut self) {
        let mut state = self.shared.lock();
        if let Some(users) = state.store_users.get_mut(&self.key) {
            if let Some(at) = users.iter().position(|user| *user == self.holder) {
                users.remove(at);
            }
            if users.is_empty() {
                state.store_users.remove(&self.key);
            }
        }
        drop(state);
        self.shared.notify();
    }
}
