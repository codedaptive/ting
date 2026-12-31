// codechi:test rit
use super::test_opener::{counting_opener, counting_opener_in, Counts};
use super::OpenProjects;
use ::shared::test_repo::TempDir;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

#[test]
fn the_hook_is_told_a_canonical_root_and_folder_it_does_not_hold_outside_the_lock() {
    let tmp = TempDir::new("proj-open-hook");
    let (a, b) = (tmp.join("a"), tmp.join("b"));
    std::fs::create_dir_all(&a).unwrap();
    std::fs::create_dir_all(&b).unwrap();
    let counts = Arc::new(Counts::default());
    let told: Arc<Mutex<Vec<(PathBuf, Option<String>, usize)>>> = Arc::default();
    let back: Arc<OnceLock<Arc<OpenProjects>>> = Arc::default();
    let (sink, reader) = (told.clone(), back.clone());
    let table = Arc::new(
        OpenProjects::new(counting_opener(counts.clone()), None)
            .with_opener_in(counting_opener_in(counts.clone(), Arc::default()))
            .with_open_hook(Arc::new(move |root: &Path, folder: Option<&str>| {
                let held = reader.get().map_or(usize::MAX, |t| t.roots().len());
                sink.lock().unwrap().push((root.to_path_buf(), folder.map(str::to_string), held));
            })),
    );
    assert!(back.set(table.clone()).is_ok());

    let other = Some(".ccting-other".to_string());
    let rows: [(&str, PathBuf, Option<&str>, bool, bool, Vec<(PathBuf, Option<String>, usize)>); 5] = [
        ("first open, another spelling", a.join("."), None, true, false, vec![(a.clone(), None, 0)]),
        ("a held root", a.clone(), None, true, false, vec![(a.clone(), None, 0)]),
        ("a row in another data folder", b.clone(), Some(".ccting-other"), true, false,
            vec![(a.clone(), None, 0), (b.clone(), other.clone(), 1)]),
        ("that row held", b.clone(), Some(".ccting-other"), true, false,
            vec![(a.clone(), None, 0), (b.clone(), other.clone(), 1)]),
        ("a closed table", b.clone(), None, false, true, vec![(a.clone(), None, 0), (b.clone(), other, 1)]),
    ];
    for (name, path, folder, opens, close, want) in rows {
        if close {
            table.close_all();
        }
        let opened = match folder {
            Some(folder) => table.open_in(&path, Some(folder)),
            None => table.open(&path),
        };
        assert_eq!(opened.is_ok(), opens, "{name}");
        assert_eq!(*told.lock().unwrap(), want, "{name}");
    }
    assert_eq!(counts.get().0, 2, "one project opened in each folder");
}

/// While the hook runs the lock is free, so another session may open the root or close the table; the table is
/// read again after the hook. Here the hook plays that session once: it opens the same root (the row it made is
/// used, so the root is opened once and held in one row), or closes the table (the call answers the shutdown).
#[test]
fn the_table_is_read_again_after_the_hook() {
    let tmp = TempDir::new("proj-open-hook-reread");
    let a = tmp.join("a");
    std::fs::create_dir_all(&a).unwrap();
    for closes in [false, true] {
        let counts = Arc::new(Counts::default());
        let back: Arc<OnceLock<Arc<OpenProjects>>> = Arc::default();
        let (reader, done) = (back.clone(), Arc::new(AtomicBool::new(false)));
        let table = Arc::new(OpenProjects::new(counting_opener(counts.clone()), None).with_open_hook(Arc::new(
            move |root: &Path, _: Option<&str>| {
                if done.swap(true, Ordering::SeqCst) {
                    return;
                }
                let table = reader.get().unwrap();
                if closes {
                    table.close_all();
                } else {
                    table.open(root).unwrap();
                }
            },
        )));
        assert!(back.set(table.clone()).is_ok());
        let opened = table.open(&a);
        if closes {
            assert_eq!(opened.err().as_deref(), Some("The server is shutting down."), "close during the hook");
            assert_eq!(counts.get().0, 0, "nothing opened after a close during the hook");
        } else {
            assert!(opened.is_ok(), "open during the hook");
            assert_eq!(counts.get().0, 1, "the root opened during the hook is not opened again");
            assert_eq!(table.roots().len(), 1, "one row");
        }
    }
}
