use super::Engine;

impl Engine {
    pub fn stop(&self) {
        std::thread::scope(|scope| {
            scope.spawn(|| (self.end_measurements)());
            self.projects.close_all();
        });
    }
}
