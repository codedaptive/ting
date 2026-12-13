use ::shared::Language;

use ::tool_support::project::test_project::TestProject;

fn rit_closes_its_readers_and_the_project_opens_again() {
    let project = TestProject::new("close", &[("a.rs", Language::Rust, 1)], true);
    project.open().close().unwrap();
    project.open().close().unwrap();
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    scenarios!(cases;
        rit_closes_its_readers_and_the_project_opens_again,
    );
}
