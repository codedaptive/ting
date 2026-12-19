use super::skips_change_count::skips_change_count;
use ::repo_state::fake_vcs::FakeVcs;
use ::repo_state::{Revision, VcsError};
use std::path::Path;

fn head(revision: Option<&'static str>) -> FakeVcs {
    FakeVcs {
        revision: Box::new(move |_| revision.map(|r| Revision(r.into())).ok_or(VcsError::Unavailable)),
        ..FakeVcs::default()
    }
}

#[test]
fn skips_change_count_only_when_nothing_pending_and_head_is_the_recorded_commit() {
    let rows: [(&str, bool, Option<&'static str>, Option<&str>, bool); 6] = [
        ("head equal, nothing pending", true, Some("abc123"), Some("abc123"), true),
        ("head moved past the recorded commit", true, Some("def456"), Some("abc123"), false),
        ("no recorded commit", true, Some("abc123"), None, false),
        ("recorded commit empty", true, Some("abc123"), Some(""), false),
        ("head unreadable", true, None, Some("abc123"), false),
        ("changes pending", false, Some("abc123"), Some("abc123"), false),
    ];
    for (case, nothing_pending, current, recorded, expected) in rows {
        let vcs = head(current);
        assert_eq!(skips_change_count(nothing_pending, &vcs, Path::new("/repo"), recorded), expected, "{case}");
    }
}
