// codechi:test rit
use super::test_opener::{counting_opener, counting_opener_in, Counts};
use ::store::location::DEFAULT_INDEX_DIR;
use super::OpenProjects;
use ::shared::test_repo::TempDir;
use std::sync::{mpsc, Arc, Mutex};
use std::time::Duration;

#[test]
fn only_an_open_of_the_same_root_waits_for_the_first_handle() {
    const LIMIT: Duration = Duration::from_secs(30);
    let tmp = TempDir::new("proj-concurrent");
    let (a, b) = (tmp.join("a"), tmp.join("b"));
    let counts = Arc::new(Counts::default());
    let open = counting_opener(counts.clone());
    let (entered, held) = mpsc::channel();
    let (release, wait) = mpsc::channel();
    let wait = Mutex::new(wait);
    let (hook, attempts) = mpsc::channel();
    let projects = OpenProjects::new(
        Arc::new(move |root| {
            if root.ends_with("a") {
                entered.send(()).unwrap();
                wait.lock().unwrap().recv_timeout(LIMIT).unwrap();
            }
            open(root)
        }),
        None,
    )
    .with_open_hook(Arc::new(move |root, _| hook.send(root.to_owned()).unwrap()));

    std::thread::scope(|scope| {
        let first = scope.spawn(|| projects.open_in(&a, None).unwrap());
        held.recv_timeout(LIMIT).unwrap();
        assert_eq!(attempts.recv_timeout(LIMIT).unwrap(), a);
        let second = scope.spawn(|| projects.open_in(&a, None).unwrap());
        assert_eq!(attempts.recv_timeout(LIMIT).unwrap(), a);
        assert_eq!(projects.open_in(&b, None).unwrap().root(), b);
        let (ping, roots) = mpsc::channel();
        let table = &projects;
        scope.spawn(move || ping.send(table.roots()).unwrap());
        assert_eq!(roots.recv_timeout(LIMIT).unwrap(), [b]);
        assert!(!second.is_finished());
        release.send(()).unwrap();
        assert!(Arc::ptr_eq(&first.join().unwrap(), &second.join().unwrap()));
        assert_eq!(counts.get(), (2, 0));
    });
}

#[test]
fn one_root_holds_a_row_per_data_folder_each_from_its_own_opener() {
    let tmp = TempDir::new("proj-open-in");
    let a = tmp.join("a");
    std::fs::create_dir_all(&a).unwrap();
    let (counts, names) = (Arc::new(Counts::default()), Arc::new(Mutex::new(Vec::new())));
    let table = OpenProjects::new(counting_opener(counts.clone()), None)
        .with_opener_in(counting_opener_in(counts.clone(), names.clone()));
    let own = table.open(&a).unwrap();
    let x = table.open_in(&a, Some(".ccting-x")).unwrap();
    let y = table.open_in(&a, Some(".ccting-y")).unwrap();
    let x_again = table.open_in(&a.join("."), Some(".ccting-x")).unwrap();
    let named_own = table.open_in(&a, Some(DEFAULT_INDEX_DIR)).unwrap();
    let unset = table.open_in(&a, None).unwrap();
    assert!(Arc::ptr_eq(&x, &x_again));
    assert!(Arc::ptr_eq(&own, &named_own) && Arc::ptr_eq(&own, &unset));
    assert!(!Arc::ptr_eq(&x, &y) && !Arc::ptr_eq(&own, &x));
    assert_eq!(own.root(), a.as_path());
    assert_eq!(x.root(), a.join(".ccting-x").as_path());
    assert_eq!(*names.lock().unwrap(), [".ccting-x", ".ccting-y"]);
    assert_eq!(counts.get(), (3, 0));
    let folders: Vec<Option<String>> =
        table.table.lock().unwrap().rows.iter().map(|r| r.folder.clone()).collect();
    assert_eq!(folders, [Some(".ccting-y".into()), Some(".ccting-x".into()), None]);
}

#[test]
fn another_folder_without_an_opener_for_it_is_refused_and_holds_nothing() {
    let tmp = TempDir::new("proj-open-in-none");
    let table = OpenProjects::new(counting_opener(Arc::new(Counts::default())), None);
    assert_eq!(
        table.open_in(&tmp.path, Some(".ccting-x")).err().as_deref(),
        Some("This server cannot open an index in the folder .ccting-x.")
    );
    assert!(table.roots().is_empty());
}

#[test]
fn open_in_reopens_a_row_whose_stamp_changed() {
    use std::sync::atomic::{AtomicUsize, Ordering};

    let counts = Arc::new(Counts::default());
    let hooks = Arc::new(AtomicUsize::new(0));
    let stamp = Arc::new(Mutex::new(String::new()));
    let projects = super::test_opener::stamped_projects(counts.clone(), hooks.clone(), stamp.clone());
    for (value, expected) in [("a", ((1, 0), 1)), ("a", ((1, 0), 1)), ("b", ((2, 1), 2))] {
        *stamp.lock().unwrap() = value.into();
        projects.open_in(std::path::Path::new("/overlay"), None).unwrap();
        assert_eq!((counts.get(), hooks.load(Ordering::SeqCst)), expected, "{value}");
    }
}
