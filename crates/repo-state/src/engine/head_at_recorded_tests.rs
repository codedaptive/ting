// codechi:test zut
use std::path::Path;

use super::head_at_recorded::head_at_recorded;
use crate::fake_vcs::FakeVcs;
use crate::{Revision, VcsError};

#[test]
fn trusts_the_watch_only_while_head_is_the_recorded_commit() {
    for (case, head, recorded, expected) in [
        ("head at the recorded commit", Some("abc"), Some("abc"), true),
        ("head moved", Some("def"), Some("abc"), false),
        ("no recorded commit", Some("abc"), None, false),
        ("empty recorded commit", Some("abc"), Some(""), false),
        ("head unreadable", None, Some("abc"), false),
    ] {
        let vcs = FakeVcs {
            revision: Box::new(move |_| head.map(|h| Revision(h.into())).ok_or(VcsError::Unavailable)),
            ..Default::default()
        };
        assert_eq!(head_at_recorded(&vcs, Path::new("/r"), recorded), expected, "{case}");
    }
}
