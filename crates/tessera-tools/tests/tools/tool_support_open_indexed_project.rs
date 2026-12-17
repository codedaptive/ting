use tool_protocol::Projects;
use std::sync::Arc;

use ::server_core_projects::projects::OpenProjects;
use ::server_core_projects::projects::ProjectOpener;
use ::shared::test_support::TempDir;
use ::shared_model::Language;

use ::tool_support_project::open_indexed_project::open_indexed_project;
use ::tool_support_project::test_project::TestProject;

fn rit_is_an_opener_the_servers_table_opens_projects_with() {
    let project = TestProject::new("opener", &[("a.rs", Language::Rust, 2)], false);
    let opener: ProjectOpener = Arc::new(open_indexed_project);
    let table = OpenProjects::new(opener, None);
    let handle = table.open(project.root()).unwrap();
    tool_protocol::contracts::project_handle(handle.as_ref(), project.root());
    let nodes = handle.answer(|p| {
        p.graph().counts().unwrap().nodes
    });
    assert_eq!(nodes, 2);
}

fn zit_the_seam_empties_the_graph_error_slot_after_each_answer() {
    let project = TestProject::new("seam-error-slot", &[("a.rs", Language::Rust, 1)], false);
    let opener: ProjectOpener = Arc::new(open_indexed_project);
    let table = OpenProjects::new(opener, None);
    let handle = table.open(project.root()).unwrap();

    handle.answer(|p| {
        p.record_error(::store_kit::StoreError::ReadOnly.into());
    });
    let second = handle.answer(|p| p.take_error());
    assert!(second.is_none());
}

fn rit_a_root_with_no_index_is_refused_with_the_open_failure() {
    let dir = TempDir::new("opener-none");
    let Err(err) = open_indexed_project(&dir.path) else {
        panic!("opened a root with no index");
    };
    assert!(
        err.starts_with("Could not open the Ting database"),
        "{err}"
    );
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    scenarios!(cases;
        rit_is_an_opener_the_servers_table_opens_projects_with,
        zit_the_seam_empties_the_graph_error_slot_after_each_answer,
        rit_a_root_with_no_index_is_refused_with_the_open_failure,
    );
}
