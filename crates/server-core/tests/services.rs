//! The server lends policy and a project table to tools through the protocol interfaces.

use server_core::allowlist::ToolAllowlist;
use server_core::anchor::index_root_admission;
use server_core::projects::{open_fake_project, project_as_any, spawn_idle_closer, FakeProject, OpenProjects};
use std::sync::{Arc, Mutex};
use tool_protocol::{Projects, RepoAnchor, ToolListing};

#[test]
fn session_policy() {
    for (policy, names) in [
        (ToolAllowlist::untold(None), vec!["explore"]),
        (ToolAllowlist::told("  node, grep, node "), vec!["node", "grep"]),
    ] {
        let listing: &dyn ToolListing = &policy;
        for name in ["", "node", "Node", "grep", "explore"] {
            assert_eq!(listing.is_listed(name), names.contains(&name));
            assert_eq!(policy.is_callable(name), policy.names.is_none() || names.contains(&name));
        }
    }
}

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
    assert_eq!(projects.open_in(&root, Some(".alternate")).err().unwrap(), "unavailable: .alternate");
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
    assert_eq!(projects.open_in(&root, None).err().unwrap(), "The server is shutting down.");
}

#[test]
fn index_boundary() {
    let root = std::env::current_dir().unwrap();
    let anchor = RepoAnchor { launch_dir: root.clone(), root: root.clone(), common_dir: None };
    assert_eq!(index_root_admission(&anchor, &root), None);
    let outside = anchor.root.parent().unwrap();
    let reason = index_root_admission(&anchor, outside).unwrap();
    assert!(reason.contains(&anchor.root.display().to_string()));
    assert!(reason.contains(&outside.display().to_string()));
}
