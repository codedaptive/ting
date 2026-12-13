//! Opening indexed projects over an explicit base stack.

use serde_json::json;
use shared::test_support::TempDir;
use shared::{Language, NodeKind};
use store::location::database_path;
use store::{LayeredStore, Store, StoreBatch};
use tool_support::project::open_indexed_project::open_indexed_project;
use tool_support::project::open_indexed_project_over::open_indexed_project_over;
use tool_support::project::test_project::TestProject;
use tool_support::project::with_indexed_project::with_indexed_project;

use crate::project::{file, node};

fn zit_plain_index_opens_as_today_with_no_stack() {
    let project = TestProject::new("opener-over-plain", &[("a.rs", Language::Rust, 2)], false);
    for handle in [
        open_indexed_project_over(project.root(), &[]).unwrap(),
        open_indexed_project(project.root()).unwrap(),
    ] {
        assert_eq!(with_indexed_project(handle.as_ref(), |p| p.graph().store().counts().unwrap().nodes), Some(2));
    }
    let missing = TempDir::new("opener-over-missing");
    let Err(error) = open_indexed_project_over(&missing.path, &[]) else {
        panic!("opened a root with no index");
    };
    assert!(error.starts_with("Could not open the Ting database"), "{error}");
}

mod zit_stale_pin_answers_guidance;

mod zit_three_layer_stale_names_the_behind_layer;

pub(crate) fn cases(cases: &mut crate::Cases) {
    scenarios!(cases;
        zit_plain_index_opens_as_today_with_no_stack,
    );
    zit_stale_pin_answers_guidance::cases(cases);
    zit_three_layer_stale_names_the_behind_layer::cases(cases);
}
