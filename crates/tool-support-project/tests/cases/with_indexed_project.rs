use std::path::PathBuf;
use std::sync::Arc;

use project_fake::FakeProject;
use tool_protocol::ProjectHandle;
use shared::Language;

use crate::test_project::TestProject;
use tool_support_project::open_indexed_project::open_indexed_project;
use tool_support_project::with_indexed_project::with_indexed_project;

#[test]
fn finds_each_opened_project_from_its_own_handle() {
    let first = TestProject::new("seam-a", &[("a.rs", Language::Rust, 1)], false);
    let second = TestProject::new("seam-b", &[("b.rs", Language::Rust, 3)], false);
    let a = open_indexed_project(first.root()).unwrap();
    let a_again = open_indexed_project(first.root()).unwrap();
    let b = open_indexed_project(second.root()).unwrap();
    let nodes = |h: &Arc<dyn ProjectHandle>| {
        with_indexed_project(h.as_ref(), |p| p.graph().store().counts().unwrap().nodes)
    };
    assert_eq!((nodes(&a), nodes(&a_again), nodes(&b)), (Some(1), Some(1), Some(3)));
    let same = with_indexed_project(a_again.as_ref(), |p| {
        std::ptr::eq(p as *const _ as *const (), Arc::as_ptr(&a_again) as *const ())
    });
    assert_eq!(same, Some(true));
}

#[test]
fn another_openers_handle_is_not_an_indexed_project() {
    let fake = FakeProject { root: PathBuf::from("/nowhere"), ..Default::default() };
    assert_eq!(with_indexed_project(&fake, |_| ()), None);
}

#[test]
fn the_seam_keeps_no_reference_to_a_project() {
    let project = TestProject::new("seam-drop", &[("a.rs", Language::Rust, 1)], false);
    let handle = open_indexed_project(project.root()).unwrap();
    let weak = Arc::downgrade(&handle);
    drop(handle);
    assert!(weak.upgrade().is_none());
}
