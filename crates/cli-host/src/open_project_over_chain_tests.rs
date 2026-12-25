// codechi:test zit
use super::open_project_over_chain::open_project_over_chain;
use super::open_status_over_chain_tests::layered;
use ::shared::test_repo::TempDir;
use ::tool_support::project::with_indexed_project;

#[test]
fn zit_open_project_over_chain_names_the_missing_database_or_own_index_dir() {
    let plain = TempDir::new("project-chain-plain");
    let stack = TempDir::new("project-chain-layered");
    let state = TempDir::new("project-chain-state");
    layered(&stack.path, None);
    for (case, root, missing) in [
        ("plain", &plain.path, plain.join(".ccting/ccting.db")),
        ("layered", &stack.path, stack.join(".ccting")),
    ] {
        let Err(error) = open_project_over_chain(&state.path, root, None) else {
            panic!("{case}: unbuilt project opened");
        };
        assert_eq!(
            error,
            format!("Could not open the Ting database at {0}: no index at {0}.", missing.display()),
            "{case}"
        );
    }
}

#[test]
fn zit_open_project_over_chain_opens_the_published_own_layer() {
    let stack = TempDir::new("project-chain-built");
    let state = TempDir::new("project-chain-built-state");
    layered(&stack.path, Some(&state.path));
    let handle = open_project_over_chain(&state.path, &stack.path, None).unwrap();
    with_indexed_project(handle.as_ref(), |project| {
        assert!(project.db_path().file_name().unwrap().to_str().unwrap().starts_with("ccting-own-"));
    }).unwrap();
}
