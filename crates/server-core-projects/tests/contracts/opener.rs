//! Test-only: an opener whose projects count their opens and closes, so a test sees when the table lets go.

use tool_protocol::ProjectHandle;
use server_core_projects::projects::{ProjectOpener, ProjectOpenerIn};
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

/// How many projects the opener opened and how many of them have closed (been dropped).
#[derive(Default)]
pub struct Counts {
    pub opened: AtomicUsize,
    pub closed: AtomicUsize,
}

impl Counts {
    pub fn get(&self) -> (usize, usize) {
        (self.opened.load(Ordering::SeqCst), self.closed.load(Ordering::SeqCst))
    }
}

struct Counted(Arc<Counts>);

impl Drop for Counted {
    fn drop(&mut self) {
        self.0.closed.fetch_add(1, Ordering::SeqCst);
    }
}

fn handle(root: &Path, counts: &Arc<Counts>) -> Arc<dyn ProjectHandle> {
    Arc::new(project_fake::FakeProject {
        root: root.to_owned(),
        guard: Some(Box::new(Counted(counts.clone()))),
        ..Default::default()
    })
}

/// An opener for other data folders that counts into `counts` and records each folder name it is asked for in
/// `names`; the handle keeps the canonical project root in every folder.
pub fn counting_opener_in(counts: Arc<Counts>, names: Arc<Mutex<Vec<String>>>) -> ProjectOpenerIn {
    Arc::new(move |root: &Path, name: &str| {
        names.lock().unwrap().push(name.to_string());
        counts.opened.fetch_add(1, Ordering::SeqCst);
        Ok(handle(root, &counts))
    })
}

/// An opener that refuses a path ending in `refused` and counts everything else into `counts`.
pub fn counting_opener(counts: Arc<Counts>) -> ProjectOpener {
    Arc::new(move |root: &Path| {
        if root.ends_with("refused") {
            return Err(format!("cannot open {}", root.display()));
        }
        counts.opened.fetch_add(1, Ordering::SeqCst);
        Ok(handle(root, &counts))
    })
}
