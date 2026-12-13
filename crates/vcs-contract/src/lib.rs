//! Shared assertions for the ccvcslib repository interface.
mod history;
mod layout;
mod tree;
use ccvcslib::{ChangesSince, Revision, Vcs, VcsError};
use std::path::Path;
use vcs_steps::Step;

/// The driver creates checkouts and supplies filesystem events. All reads go through Vcs.
pub enum Scenario<'a> {
    Checkout {
        init: &'a dyn Fn(&Path),
        apply: &'a dyn Fn(&Path, Step<'_, VcsError>),
    },
    Failure(VcsError),
}

fn commit(vcs: &impl ccvcslib::VcsWrites, dir: &Path) -> Revision {
    let id = vcs.commit_index(dir, "test", "test@example.org", "snapshot").unwrap();
    assert!(matches!(id.0.len(), 40 | 64) && id.0.bytes().all(|b| b.is_ascii_hexdigit()));
    id
}

/// Run the same assertions on a fresh checkout or a client whose reads have been stopped.
pub fn contract(vcs: &impl Vcs, tmp: &Path, scenario: Scenario<'_>) {
    let (init, apply) = match scenario {
        Scenario::Checkout { init, apply } => (init, apply),
        Scenario::Failure(error) => {
            assert_eq!(vcs.revision(tmp), Err(error.clone()));
            assert_eq!(vcs.working_copy_root(tmp), Err(error));
            return;
        }
    };
    let main = tmp.join("main");
    let linked = tmp.join("linked");
    let broken = tmp.join("broken");
    init(&main);
    apply(&main, Step::Write("README.md", "first\n"));
    apply(&main, Step::Write("src/deep/sub/leaf.ts", "leaf\n"));
    ccvcslib::VcsWrites::stage_all(vcs, &main).unwrap();
    let first = commit(vcs, &main);
    assert_eq!(vcs.changes(&main, &ChangesSince::LastRevision), Ok(None));
    tree::clean_tree(vcs, &main);
    tree::outside_tree(vcs, &tmp);
    assert_eq!(vcs.revision(&tmp), Err(VcsError::NotAWorkingCopy));
    assert_eq!(vcs.resolve_revision(&tmp, "HEAD"), Err(VcsError::NotAWorkingCopy));
    apply(&main, Step::Link(&linked));
    apply(&broken, Step::BrokenMarker);
    layout::paths(vcs, &tmp);
    tree::linked_tree(vcs, &linked, &main);
    apply(&linked, Step::Write("new.ts", "new\n"));
    assert!(!vcs.tracked_changes(&linked).unwrap());
    ccvcslib::VcsWrites::stage_all(vcs, &linked).unwrap();
    assert!(vcs.tracked_changes(&linked).unwrap());
    let next = commit(vcs, &linked);
    history::history(vcs, &linked, &first, &next);
    layout::worktrees(vcs, &tmp, &first, &next);
    apply(&linked, Step::LeaveOut("src/deep/sub/leaf.ts"));
    tree::sparse_tree(vcs, &linked);
    let nested = main.join("nested");
    init(&nested);
    let pin = commit(vcs, &nested);
    vcs.record_nested_repository(&main, "nested", &pin).unwrap();
    commit(vcs, &main);
    commit(vcs, &nested);
    tree::nested_tree(vcs, &main);
    apply(&nested, Step::Ignore("build"));
    apply(&nested, Step::Write("README.md", "tracked"));
    vcs.stage_all(&nested).unwrap();
    commit(vcs, &nested);
    apply(&nested, Step::Write("build/a", "ignored"));
    apply(&nested, Step::Write("new.ts", "new"));
    apply(&nested, Step::Remove("README.md"));
    tree::dirty_tree(vcs, &nested);
    let edits = tmp.join("edits");
    assert_eq!(vcs.make_repository(&edits), Ok(()));
    assert_eq!(vcs.working_copy_root(&edits), Ok(edits.clone()));
    history::edits(vcs, &edits, apply);
}
