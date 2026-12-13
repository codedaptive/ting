use ccvcslib::{Stop, Vcs, VcsError};
use std::path::Path;
use vcs_contract::{contract, Scenario};
use vcs_fake::Repository;
use vcs_steps::Step;

#[test]
fn in_memory() {
    let repo = Repository::default();
    contract(&repo, Path::new("/fixture"), Scenario::Checkout {
        init: &|root| repo.make_repository(root).unwrap(),
        apply: &|root, step| repo.apply(root, step).unwrap(),
    });
}

#[test]
fn unavailable_and_stopped() {
    let root = Path::new("/fixture");
    for error in [
        VcsError::Unavailable,
        VcsError::Stopped { stop: Stop::DeadlinePassed, locks_left: vec![] },
        VcsError::Stopped { stop: Stop::Cancelled, locks_left: vec![] },
    ] {
        let repo = Repository::default();
        repo.make_repository(root).unwrap();
        for method in ["revision", "working_copy_root"] {
            repo.apply(root, Step::Fail(method, error.clone())).unwrap();
        }
        contract(&repo, root, Scenario::Failure(error));
    }
}
