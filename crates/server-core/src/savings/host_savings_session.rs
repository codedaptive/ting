use super::{HostSavings, SavingsSession, append_savings_line, credit_in_keys_file, safe_session_key, savings_log_line};
use std::path::Path;
use std::time::SystemTime;

impl SavingsSession for HostSavings {
    fn counts(&self) -> bool {
        safe_session_key(&self.session).is_some()
    }

    fn line_on(&self) -> bool {
        self.line
    }

    fn credit(&self, files: &[(String, String)]) -> Vec<String> {
        if let (Some(dir), Some(key)) = (&self.state_dir, safe_session_key(&self.session)) {
            return credit_in_keys_file(dir, key, files);
        }
        let mut memory = self.memory.lock().unwrap_or_else(|error| error.into_inner());
        files.iter().filter(|&pair| memory.insert(pair.clone())).map(|pair| pair.0.clone()).collect()
    }

    fn record(&self, folder: &Path, verb: &str, output_tokens: u64, baseline_tokens: u64) {
        let Some(dir) = &self.state_dir else { return };
        let now = SystemTime::UNIX_EPOCH.elapsed().unwrap_or_default().as_secs();
        let session = safe_session_key(&self.session).unwrap_or_default();
        append_savings_line(dir, &savings_log_line(now, folder, verb, output_tokens, baseline_tokens, session));
    }
}
