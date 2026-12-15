use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{mpsc, Mutex};

use server_pin_api::PinnedOpenerDeps;

/// Record open attempts, holds and messages in memory.
pub struct FakeDeps {
    pub skipped: Mutex<HashMap<PathBuf, &'static str>>,
    pub roots: Mutex<Result<Vec<PathBuf>, String>>,
    pub already_open: Mutex<HashSet<PathBuf>>,
    pub results: Mutex<HashMap<PathBuf, Result<(), String>>>,
    pub opens: Mutex<Vec<PathBuf>>,
    pub logs: Mutex<Vec<String>>,
    pub gate: Mutex<Option<(mpsc::Sender<()>, mpsc::Receiver<()>)>>,
}

impl FakeDeps {
    /// Start with indexed roots in registry order and no holds.
    pub fn new(roots: Vec<PathBuf>) -> Self {
        Self {
            skipped: Mutex::default(),
            roots: Mutex::new(Ok(roots)),
            already_open: Mutex::new(HashSet::new()),
            results: Mutex::new(HashMap::new()),
            opens: Mutex::new(Vec::new()),
            logs: Mutex::new(Vec::new()),
            gate: Mutex::new(None),
        }
    }
}

impl PinnedOpenerDeps for FakeDeps {
    fn unopenable_reason(&self, root: &Path) -> Option<&'static str> {
        if let Some(reason) = self.skipped.lock().unwrap().get(root) {
            return Some(*reason);
        }
        let roots = self.roots.lock().unwrap();
        (!roots.as_ref().is_ok_and(|paths| paths.iter().any(|p| p == root))).then_some("directory is gone")
    }

    fn is_open(&self, root: &Path) -> bool {
        self.already_open.lock().unwrap().contains(root)
    }

    fn open(&self, root: &Path) -> Result<(), String> {
        self.opens.lock().unwrap().push(root.to_path_buf());
        if let Some((entered, release)) = self.gate.lock().unwrap().take() {
            entered.send(()).unwrap();
            release.recv().unwrap();
        }
        if let Some(result) = self.results.lock().unwrap().get(root) {
            result.clone()?;
        }
        self.already_open.lock().unwrap().insert(root.into());
        Ok(())
    }

    fn log(&self, line: &str) {
        self.logs.lock().unwrap().push(line.to_owned());
    }

    fn list_pinned(&self) -> Result<Vec<PathBuf>, String> {
        self.roots.lock().unwrap().clone()
    }
}
