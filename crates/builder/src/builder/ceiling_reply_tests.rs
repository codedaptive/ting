// codechi:test zut
use std::cell::Cell;
use std::path::Path;

use super::ceiling_reply::ceiling_reply;
use super::{BuilderRequest, OverCeiling};
use serde_json::json;

#[test]
fn ceiling_reply_checks_only_requests_for_work() {
    let ensure = |id| BuilderRequest::Ensure {
        id,
        project_path: "/project".into(),
        anchor_root: None,
        folder: None,
    };
    let index = BuilderRequest::Index { id: 2, root: "/index".into(), folder: None, quiet: false };
    let release = BuilderRequest::Release { id: 4, root: "/released".into(), folder: None };
    let freshness = BuilderRequest::CheckFreshness { id: 5, root: "/fresh".into(), folder: None };
    for (request, over, calls, expected) in [
        (ensure(1), true, 1, Some((1, ::shared::git::canonical_path(Path::new("/project")).display().to_string()))),
        (index, true, 1, Some((2, "/index".into()))),
        (freshness, true, 1, Some((5, "/fresh".into()))),
        (BuilderRequest::CheckFreshness { id: 6, root: "/fresh".into(), folder: None }, false, 1, None),
        (ensure(3), false, 1, None),
        (release, true, 0, None),
    ] {
        let count = Cell::new(0);
        let reply = ceiling_reply(&request, |path| {
            count.set(count.get() + 1);
            over.then(|| OverCeiling { root: path.display().to_string(), levels: 9 })
        });
        assert_eq!(count.get(), calls, "{request:?}");
        if let Some((id, root)) = expected {
            let reply = reply.expect("over-ceiling request must be refused");
            assert_eq!(reply.id, id);
            assert!(!reply.ok);
            assert_eq!(reply.error_name.as_deref(), Some("LineageCeilingError"));
            assert_eq!(reply.result, Some(json!({"root": root, "levels": 9})));
        } else {
            assert_eq!(reply, None, "{request:?}");
        }
    }
}
