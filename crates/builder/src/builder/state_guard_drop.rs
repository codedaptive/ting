use super::state_guard::StateGuard;

impl Drop for StateGuard<'_> {
    fn drop(&mut self) {
        self.publish();
    }
}
