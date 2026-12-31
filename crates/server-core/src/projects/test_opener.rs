//! Test-only: an opener whose projects count their opens and closes, so a test sees when the table lets go.

use super::{ProjectHandle, ProjectOpener, ProjectOpenerIn};
use std::path::{Path, PathBuf};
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
        (
            self.opened.load(Ordering::SeqCst),
            self.closed.load(Ordering::SeqCst),
        )
    }
}

struct Counted {
    root: PathBuf,
    counts: Arc<Counts>,
}

impl ProjectHandle for Counted {
    fn root(&self) -> &Path {
        &self.root
    }
}

impl Drop for Counted {
    fn drop(&mut self) {
        self.counts.closed.fetch_add(1, Ordering::SeqCst);
    }
}

/// An opener for other data folders that counts into `counts` and records each folder name it is asked for in
/// `names`; its handle's root is the root joined with that name, so a test sees which opener made it.
pub fn counting_opener_in(counts: Arc<Counts>, names: Arc<Mutex<Vec<String>>>) -> ProjectOpenerIn {
    Arc::new(move |root: &Path, name: &str| {
        names.lock().unwrap().push(name.to_string());
        counts.opened.fetch_add(1, Ordering::SeqCst);
        Ok(Arc::new(Counted {
            root: root.join(name),
            counts: counts.clone(),
        }) as Arc<dyn ProjectHandle>)
    })
}

/// An opener that refuses a path ending in `refused` and counts everything else into `counts`.
pub fn counting_opener(counts: Arc<Counts>) -> ProjectOpener {
    Arc::new(move |root: &Path| {
        if root.ends_with("refused") {
            return Err(format!("cannot open {}", root.display()));
        }
        counts.opened.fetch_add(1, Ordering::SeqCst);
        Ok(Arc::new(Counted {
            root: root.to_path_buf(),
            counts: counts.clone(),
        }) as Arc<dyn ProjectHandle>)
    })
}

pub(super) fn stamped_projects(
    counts: Arc<Counts>,
    hooks: Arc<AtomicUsize>,
    stamp: Arc<Mutex<String>>,
) -> super::OpenProjects {
    super::OpenProjects::new(counting_opener(counts), None)
        .with_project_stamp(Arc::new(move |_, _| stamp.lock().unwrap().clone()))
        .with_open_hook(Arc::new(move |_, _| {
            hooks.fetch_add(1, Ordering::SeqCst);
        }))
}

pub fn counting_status_opener(counts: Arc<Counts>) -> super::StatusOpener {
    let open = counting_opener(counts);
    Arc::new(move |root, _| Ok(open(root)?))
}
