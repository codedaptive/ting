// codechi:test zut
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use super::layer_reader_tests::memory;
use super::OwnedLayerFileSource;
use crate::{ChangedPath, OwnRepository, Revision, SiblingWorkingCopy, Vcs, VcsError, WorkingCopyFiles};
use ::shared::git::canonical_path;
use ::shared::{FileRequest, FileSource};

struct MovingHead {
    top: PathBuf,
    head: Arc<Mutex<String>>,
    builds: AtomicUsize,
}

impl Vcs for MovingHead {
    fn working_copy_root(&self, _: &Path) -> Result<PathBuf, VcsError> {
        Ok(self.top.clone())
    }

    fn revision(&self, _: &Path) -> Result<Revision, VcsError> {
        Ok(Revision(self.head.lock().unwrap().clone()))
    }

    fn own_repository(&self, dir: &Path) -> Result<OwnRepository, VcsError> {
        Ok(if dir == self.top { OwnRepository::Embedded } else { OwnRepository::None })
    }

    fn sparse_leaves_out(&self, _: &Path, path: &str) -> Result<bool, VcsError> {
        Ok(path.starts_with("out/"))
    }

    fn is_sparse(&self, _: &Path) -> Result<bool, VcsError> {
        self.builds.fetch_add(1, Ordering::Relaxed);
        Ok(true)
    }

    fn changed_between(&self, _: &Path, _: &Revision, _: &Revision) -> Result<Vec<ChangedPath>, VcsError> {
        Err(VcsError::Unavailable)
    }

    fn dirty_paths(&self, _: &Path) -> Result<Vec<String>, VcsError> {
        Err(VcsError::Unavailable)
    }

    fn files(&self, _: &Path) -> Result<WorkingCopyFiles, VcsError> {
        Err(VcsError::Unavailable)
    }

    fn is_ignored(&self, _: &Path, _: &Path) -> Result<bool, VcsError> {
        Err(VcsError::Unavailable)
    }

    fn ignored_folders(&self, _: &Path) -> Result<Vec<String>, VcsError> {
        Err(VcsError::Unavailable)
    }

    fn ignore_rule_files(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> {
        Err(VcsError::Unavailable)
    }

    fn nested_repositories(&self, _: &Path) -> Result<Vec<String>, VcsError> {
        Err(VcsError::Unavailable)
    }

    fn untracked_folders(&self, _: &Path) -> Result<Vec<String>, VcsError> {
        Err(VcsError::Unavailable)
    }

    fn shared_store(&self, _: &Path) -> Result<PathBuf, VcsError> {
        Err(VcsError::Unavailable)
    }

    fn sibling_working_copies(&self, _: &Path) -> Result<Vec<SiblingWorkingCopy>, VcsError> {
        Err(VcsError::Unavailable)
    }

    fn revision_distance(&self, _: &Path, _: &Revision, _: &Revision) -> Result<u64, VcsError> {
        Err(VcsError::Unavailable)
    }
}

#[test]
fn read_files_reuses_the_verdict_until_head_moves() {
    fn needs<T: Send + Sync + 'static>() {}
    needs::<OwnedLayerFileSource>();

    let top = canonical_path(Path::new("/owned-layer-zut/top"));
    let head = Arc::new(Mutex::new(String::from("one")));
    let vcs = Arc::new(MovingHead {
        top: top.clone(),
        head: head.clone(),
        builds: AtomicUsize::new(0),
    });
    let disk = memory(&top, &[("top/in/a.rs", "disk a")]);
    let one = memory(&top, &[("top/out/b.rs", "commit one b")]);
    let two = memory(&top, &[("top/out/b.rs", "commit two b")]);
    let received = Arc::new(Mutex::new(None));
    let record = received.clone();
    let commit = move |revision: Option<&Revision>, read: &mut dyn FnMut(&dyn FileSource)| {
        *record.lock().unwrap() = revision.cloned();
        match revision.map(|rev| rev.0.as_str()) {
            Some("one") => read(&one),
            Some("two") => read(&two),
            other => panic!("unexpected revision {other:?}"),
        }
    };
    let requests = ["out/b.rs", "in/a.rs"].map(|path| FileRequest {
        path: top.join(path),
        size: None,
    });
    let source = OwnedLayerFileSource::new(vcs.clone(), top, Arc::new(disk), Arc::new(commit));
    for (revision, expected, builds) in [
        ("one", "commit one b", 1),
        ("one", "commit one b", 1),
        ("two", "commit two b", 2),
    ] {
        *head.lock().unwrap() = revision.into();
        let results = source.read_files(&requests, 1024);
        assert_eq!(results.len(), 2);
        for (result, text) in results.into_iter().zip([expected, "disk a"]) {
            assert_eq!(result.unwrap().bytes.as_deref(), Some(text.as_bytes()), "{revision}");
        }
        assert_eq!(vcs.builds.load(Ordering::Relaxed), builds, "{revision}");
        assert_eq!(received.lock().unwrap().take(), Some(Revision(revision.into())));
    }
}
