use ccvcslib::Vcs;
use vcs_steps::Step;
use std::path::Path;
use vcs_fake::Repository;
use tool_support_checkpoint::{checkpoint_of_wait, format_checkpoint_text, AnswerCheckpoint, Dirty, FreshWait};

fn fixture() -> Repository {
    let root = Path::new("/project");
    let vcs = Repository::default();
    vcs.make_repository(root).unwrap();
    vcs.commit_index(root, "a", "a@b", "first").unwrap();
    vcs.apply(root, Step::Write("changed.rs", "a")).unwrap();
    vcs
}

#[test]
fn carries_wait_fields_and_reads_head_and_dirty() {
    let wait = FreshWait { pending: Some(3), waited_ms: 27, timed_out: true, sync_error: Some("boom".into()) };
    let vcs = fixture();
    let root = Path::new("/project");
    assert_eq!(
        checkpoint_of_wait(root, &vcs, wait),
        AnswerCheckpoint {
            head: Some(vcs.revision(root).unwrap().0),
            dirty: Dirty::Hash("a93386ceb76628e15f74d16386f7ccad881fd20e7017d4abf6e7f708de2d541b".into()),
            pending: Some(3),
            fresh: false,
            waited_ms: 27,
            timed_out: true,
            sync_error: Some("boom".into()),
        }
    );
}

#[test]
fn freshness_requires_measured_zero() {
    for (pending, fresh) in [(Some(0), true), (Some(1), false), (None, false)] {
        let wait = FreshWait { pending, waited_ms: 0, timed_out: false, sync_error: None };
        let checkpoint = checkpoint_of_wait(Path::new("/project"), &fixture(), wait);
        assert_eq!(checkpoint.fresh, fresh);
    }
}

#[test]
fn sync_error_wait_formats_the_read_only_note() {
    let wait = FreshWait {
        pending: Some(3),
        waited_ms: 7,
        timed_out: false,
        sync_error: Some("this session holds the index read-only".into()),
    };
    let checkpoint = checkpoint_of_wait(Path::new("/project"), &fixture(), wait);
    assert!(format_checkpoint_text(&checkpoint).ends_with("Note: the index could not be synced (this session holds the index read-only); 3 files are pending, and this answer may not reflect them."));
}
