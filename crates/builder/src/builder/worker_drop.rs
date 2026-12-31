use std::time::Duration;

use super::worker::Worker;

impl Drop for Worker<'_> {
    fn drop(&mut self) {
        loop {
            let mut child = self.child.lock().unwrap_or_else(|e| e.into_inner());
            if !self.completed {
                let _ = child.kill();
                let _ = child.wait();
                break;
            }
            match child.try_wait() {
                Ok(Some(_)) => break,
                Ok(None) => {
                    drop(child);
                    std::thread::sleep(Duration::from_millis(5));
                }
                Err(_) => self.completed = false,
            }
        }
        self.shared.lock().workers.remove(self.id);
    }
}
