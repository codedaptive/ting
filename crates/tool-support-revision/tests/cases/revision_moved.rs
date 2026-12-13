use ::ccvcslib::{
    ChangedPath, Changes, ChangesSince, Revision, SiblingWorkingCopy, Vcs, VcsError, WorkingCopyFiles,
};
use ::store::{IndexCompletion, LayerId, LayerState};
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use tool_support_revision::revision_move::RevisionMove;
use tool_support_revision::revision_moved::revision_moved;

/// A `Vcs` answering `revision` with `head` (`None`: unavailable) and `changes` with `changed` (`None`: nothing could
/// be read), recording each `changes` starting point it is asked for. `moved_files_tests.rs` uses it too.
pub(super) struct FakeVcs {
    pub head: Option<&'static str>,
    pub changed: Option<Vec<ChangedPath>>,
    pub asked: RefCell<Vec<ChangesSince>>,
}

impl Vcs for FakeVcs {
    fn revision(&self, _: &Path) -> Result<Revision, VcsError> {
        self.head.map(|head| Revision(head.into())).ok_or(VcsError::Unavailable)
    }
    fn changes(&self, _: &Path, since: &ChangesSince) -> Result<Option<Changes>, VcsError> {
        self.asked.borrow_mut().push(since.clone());
        Ok(self.changed.clone().map(|paths| Changes { paths, patch: None }))
    }
    fn resolve_revision(&self, _: &Path, _: &str) -> Result<Option<Revision>, VcsError> {
        unimplemented!()
    }
    fn common_ancestor(&self, _: &Path, _: &str) -> Result<Option<Revision>, VcsError> {
        unimplemented!()
    }
    fn tracked_changes(&self, _: &Path) -> Result<bool, VcsError> {
        unimplemented!()
    }
    fn changed_between(&self, _: &Path, _: &Revision, _: &Revision) -> Result<Vec<ChangedPath>, VcsError> {
        unimplemented!()
    }
    fn dirty_paths(&self, _: &Path) -> Result<Vec<String>, VcsError> {
        unimplemented!()
    }
    fn files(&self, _: &Path) -> Result<WorkingCopyFiles, VcsError> {
        unimplemented!()
    }
    fn is_ignored(&self, _: &Path, _: &Path) -> Result<bool, VcsError> {
        unimplemented!()
    }
    fn ignored_folders(&self, _: &Path) -> Result<Vec<String>, VcsError> {
        unimplemented!()
    }
    fn ignore_rule_files(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> {
        unimplemented!()
    }
    fn nested_repositories(&self, _: &Path) -> Result<Vec<String>, VcsError> {
        unimplemented!()
    }
    fn untracked_folders(&self, _: &Path) -> Result<Vec<String>, VcsError> {
        unimplemented!()
    }
    fn shared_store(&self, _: &Path) -> Result<PathBuf, VcsError> {
        unimplemented!()
    }
    fn sibling_working_copies(&self, _: &Path) -> Result<Vec<SiblingWorkingCopy>, VcsError> {
        unimplemented!()
    }
    fn working_copy_root(&self, _: &Path) -> Result<PathBuf, VcsError> {
        unimplemented!()
    }
    fn revision_distance(&self, _: &Path, _: &Revision, _: &Revision) -> Result<u64, VcsError> {
        unimplemented!()
    }
}

fn state(revision: Option<&str>) -> LayerState {
    LayerState {
        layer: LayerId::new("/repo/.ccting/ccting.db"),
        recorded_revision: revision.map(str::to_string),
        writes: 1,
        completion: IndexCompletion::Complete,
    }
}

const FIRST: &str = "1111111111111111111111111111111111111111";
const SECOND: &str = "2222222222222222222222222222222222222222";

#[test]
fn revision_moved_reports_a_head_that_differs_from_the_top_layers_record() {
    let moved =
        |recorded: &str, head: &str| Some(RevisionMove { recorded: recorded.into(), head: Some(head.into()) });
    let no_head = |recorded: &str| Some(RevisionMove { recorded: recorded.into(), head: None });
    let rows = [
        ("checkout to an older commit", vec![state(Some(SECOND))], Some(FIRST), moved(SECOND, FIRST)),
        ("same revision", vec![state(Some(FIRST))], Some(FIRST), None),
        (
            "same revision, HEAD with a newline",
            vec![state(Some(FIRST))],
            Some("1111111111111111111111111111111111111111\n"),
            None,
        ),
        ("full write in flight", vec![state(Some(""))], Some(FIRST), moved("", FIRST)),
        ("never recorded", vec![state(None)], Some(FIRST), None),
        ("no states", vec![], Some(FIRST), None),
        ("HEAD unreadable", vec![state(Some(SECOND))], None, no_head(SECOND)),
        ("HEAD blank", vec![state(Some(SECOND))], Some("  \n"), no_head(SECOND)),
        ("full write in flight, HEAD blank", vec![state(Some(""))], Some(""), None),
        ("full write in flight, HEAD unreadable", vec![state(Some(""))], None, None),
        ("only the top layer is read", vec![state(Some(FIRST)), state(Some(SECOND))], Some(FIRST), None),
        (
            "top layer moved, base level",
            vec![state(Some(SECOND)), state(Some(FIRST))],
            Some(FIRST),
            moved(SECOND, FIRST),
        ),
    ];
    for (name, states, head, expected) in rows {
        let vcs = FakeVcs { head, changed: None, asked: RefCell::new(Vec::new()) };
        assert_eq!(revision_moved(&vcs, Path::new("/repo"), &states), expected, "{name}");
    }
}
