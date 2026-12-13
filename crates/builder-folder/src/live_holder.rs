//! Test support: `LiveHolder`, another live process standing in for another lock holder.

use std::path::Path;
use std::process::{Child, Command};

use host_lock::writer::writer_pid_path;

/// A live child, killed when dropped: a pid that `is_process_alive` answers true for and that is not this process.
pub struct LiveHolder(Child);

impl LiveHolder {
    pub fn start() -> LiveHolder {
        #[cfg(not(windows))]
        let child = Command::new("sleep").arg("600").spawn().unwrap();
        #[cfg(windows)]
        let child = Command::new("cmd").args(["/C", "pause"]).stdin(std::process::Stdio::piped()).spawn().unwrap();
        LiveHolder(child)
    }

    pub fn pid(&self) -> u32 {
        self.0.id()
    }

    /// Writes its record to the given lock file, as that process would have taken the lock, and returns the bytes.
    pub fn holds(&self, root: &Path, file: &str) -> Vec<u8> {
        let record = format!("{{\"pid\":{},\"mode\":\"direct\",\"startedAt\":1}}\n", self.pid());
        let path = writer_pid_path(root, file);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, &record).unwrap();
        record.into_bytes()
    }
}

impl Drop for LiveHolder {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}
