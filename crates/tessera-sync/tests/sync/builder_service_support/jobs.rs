use super::*;

/// The `builder.log` lines a service wrote, which a test waits on.
#[derive(Default)]
pub struct JobLines {
    lines: Mutex<Vec<String>>,
    added: Condvar,
}

impl JobLines {
    pub(super) fn push(&self, line: &str) {
        self.lines.lock().unwrap().push(line.to_string());
        self.added.notify_all();
    }

    pub fn all(&self) -> Vec<String> {
        self.lines.lock().unwrap().clone()
    }

    /// Whether a job of `kind` on `root` has ended ok.
    pub fn ended_ok(&self, kind: &str, root: &str) -> bool {
        self.all().iter().any(|l| l.ends_with(&format!(" job end {kind} {root} ok")))
    }

    /// Waits for a successful job end under `EVENT_HANG_GUARD`; returns whether it arrived.
    pub fn wait_ended_ok(&self, kind: &str, root: &str) -> bool {
        let end = format!(" job end {kind} {root} ok");
        self.wait_for(|lines| lines.iter().any(|line| line.ends_with(&end)))
    }

    /// Checks `check` at each job line under `EVENT_HANG_GUARD`, including lines already recorded.
    pub fn wait_for(&self, check: impl Fn(&[String]) -> bool) -> bool {
        let deadline = Instant::now() + EVENT_HANG_GUARD;
        let mut lines = self.lines.lock().unwrap();
        loop {
            if check(&lines) {
                return true;
            }
            let now = Instant::now();
            if now >= deadline {
                return false;
            }
            lines = self.added.wait_timeout(lines, deadline - now).unwrap().0;
        }
    }
}
