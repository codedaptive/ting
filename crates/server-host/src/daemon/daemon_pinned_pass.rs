use super::Daemon;

impl Daemon {
    pub fn pinned_pass(&self) {
        if self.host.is_stopping() {
            return;
        }
        if let Some(opener) = &self.housekeeping.opener {
            opener.pass();
        }
    }
}
