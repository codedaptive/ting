// codechi:test zut
use super::hold_key::HoldKey;
use super::opens_hold::opens_hold;
use crate::{JobKind::*, QueuedJob};

#[test]
fn only_jobs_that_open_this_root_and_folder_justify_waiting() {
    let key = HoldKey { root: "/a".into(), folder: Some("alt".into()) };
    for (kind, root, folder, expected) in [
        (Open, "/a", Some("alt"), true),
        (ColdBuild, "/a", Some("alt"), true),
        (Seed, "/a", Some("alt"), true),
        (CatchUp, "/a", Some("alt"), false),
        (Open, "/a", None, false),
        (Open, "/b", Some("alt"), false),
    ] {
        let job = QueuedJob {
            id: "job".into(),
            kind,
            root: root.into(),
            folder: folder.map(String::from),
            paths: vec![],
            also_roots: vec![],
            attempt: 0,
            not_before_ms: 0,
            graph: None,
        };
        assert_eq!(opens_hold(&job, &key), expected, "{job:?}");
    }
}
