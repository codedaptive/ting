use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{mpsc, Mutex};

use super::PinnedOpenerDeps;
use crate::pinned_open::PinnedOpenFailure;

pub struct FakeDeps {
    pub roots: Mutex<Result<Vec<PathBuf>, String>>,
    pub held: Mutex<HashSet<PathBuf>>,
    pub already_open: Mutex<HashSet<PathBuf>>,
    pub results: Mutex<HashMap<PathBuf, Result<(), PinnedOpenFailure>>>,
    pub opens: Mutex<Vec<PathBuf>>,
    pub logs: Mutex<Vec<String>>,
    pub gate: Mutex<Option<(mpsc::Sender<()>, mpsc::Receiver<()>)>>,
}

impl FakeDeps {
    pub fn new(roots: Vec<PathBuf>) -> Self {
        Self {
            roots: Mutex::new(Ok(roots)),
            held: Mutex::new(HashSet::new()),
            already_open: Mutex::new(HashSet::new()),
            results: Mutex::new(HashMap::new()),
            opens: Mutex::new(Vec::new()),
            logs: Mutex::new(Vec::new()),
            gate: Mutex::new(None),
        }
    }
}

impl PinnedOpenerDeps for FakeDeps {
    fn is_open(&self, root: &Path) -> bool {
        self.already_open.lock().unwrap().contains(root)
    }

    fn is_held(&self, root: &Path) -> bool {
        self.held.lock().unwrap().contains(root)
    }

    fn open(&self, root: &Path) -> Result<(), PinnedOpenFailure> {
        self.opens.lock().unwrap().push(root.to_path_buf());
        if let Some((entered, release)) = self.gate.lock().unwrap().take() {
            entered.send(()).unwrap();
            release.recv().unwrap();
        }
        self.results.lock().unwrap().get(root).cloned().unwrap_or(Ok(()))
    }

    fn log(&self, line: &str) {
        self.logs.lock().unwrap().push(line.to_owned());
    }

    fn list_pinned(&self) -> Result<Vec<PathBuf>, String> {
        self.roots.lock().unwrap().clone()
    }
}

pub fn indexed(root: &Path) {
    let db = ::store::location::database_path(root);
    std::fs::create_dir_all(db.parent().unwrap()).unwrap();
    std::fs::write(db, "").unwrap();
}
