use super::BuilderService;

impl BuilderService {
    pub fn is_idle(&self) -> bool {
        let state = self.shared.lock();
        state.live_runners.is_empty()
            && state.queue.is_idle()
            && state.holds.values().all(|hold| hold.closed || hold.store.is_none())
    }
}
