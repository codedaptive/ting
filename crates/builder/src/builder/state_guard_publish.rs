use super::state_guard::StateGuard;

impl StateGuard<'_> {
    pub(super) fn publish(&mut self) {
        if self.dirty {
            self.dirty = false;
            self.shared.publish_status(self);
        }
    }
}
