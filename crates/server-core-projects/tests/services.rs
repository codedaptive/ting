use project_fake::{open_fake_project, FakeProject};
use server_core_projects::projects::{project_as_any, spawn_idle_closer, OpenProjects};
use std::sync::{Arc, Mutex};
use tool_protocol::{contracts, Projects};

#[test]
fn open_and_release() {
    let root = std::env::current_dir().unwrap().canonicalize().unwrap();
    let opened = Arc::new(Mutex::new(Vec::new()));
    let events = opened.clone();
    let table = OpenProjects::new(open_fake_project(), None)
        .with_open_hook(Arc::new(move |path| events.lock().unwrap().push(path.to_owned())))
        .with_opener_in(Arc::new(|_, name| Err(format!("unavailable: {name}"))));
    assert!(table.roots().is_empty());
    assert_eq!(table.idle_timeout(), None);
    assert!(table.set_pin_check(Arc::new(|_| false)));
    assert!(!table.set_pin_check(Arc::new(|_| true)));
    let projects: &dyn Projects = &table;
    let first = projects.open(&root).unwrap();
    assert_eq!(first.root(), root);
    assert!(project_as_any(first.as_ref()).is::<FakeProject>());
    assert!(Arc::ptr_eq(&first, &projects.open(&root.join(".")).unwrap()));
    assert_eq!(
        projects.open_in(&root, Some(".alternate")).err().unwrap(),
        "unavailable: .alternate"
    );
    assert_eq!(*opened.lock().unwrap(), [root.clone()]);
    drop(first);
    assert!(table.release(&root));
    assert!(!table.release(&root));
    drop(projects.open(&root).unwrap());
    assert_eq!(opened.lock().unwrap().len(), 2);
}

#[test]
fn shutdown() {
    let root = std::env::current_dir().unwrap();
    let table = Arc::new(OpenProjects::new(Arc::new(|_| Err("closed".into())), None));
    let closer = spawn_idle_closer(table.clone());
    let projects: &dyn Projects = table.as_ref();
    assert_eq!(projects.open(&root).err().unwrap(), "closed");
    assert!(table.roots().is_empty());
    table.close_all();
    closer.join().unwrap();
    assert_eq!(
        projects.open_in(&root, None).err().unwrap(),
        "The server is shutting down."
    );
}

#[test]
fn opens() {
    let opener = open_fake_project();
    let table = OpenProjects::new(
        Arc::new(move |root| {
            if root.ends_with("closed") {
                Err(format!("Cannot open {}", root.display()))
            } else {
                opener(root)
            }
        }),
        None,
    )
    .with_opener_in(Arc::new(|root, name| {
        if name == "bad" {
            Err(format!("No opener for {name}"))
        } else {
            open_fake_project()(root)
        }
    }));
    contracts::projects(&table, &std::env::current_dir().unwrap().canonicalize().unwrap());
}
