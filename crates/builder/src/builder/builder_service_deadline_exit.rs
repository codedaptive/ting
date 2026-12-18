use super::BuilderService;

impl BuilderService {
    pub fn deadline_exit(&self) -> Option<String> {
        self.shared.lock().deadline_exit.clone()
    }
}
