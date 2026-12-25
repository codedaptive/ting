// codechi:test zit
use super::open_project_over_chain::open_project_over_chain;
use super::open_status_over_chain_tests::layered;
use ::shared::test_repo::TempDir;

#[test]
fn zit_open_project_over_chain_names_the_missing_database_or_own_index_dir() {
    let plain = TempDir::new("project-chain-plain");
    let stack = TempDir::new("project-chain-layered");
    let state = TempDir::new("project-chain-state");
    layered(&stack.path);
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

