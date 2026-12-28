use super::await_lineage::await_lineage;
use ::server_core::deadline::{Deadline, SystemClock};
use ::server_core::projects::{StatusLineageRead, StatusLineageRow};
use ::store::registry::{LineageNewest, LineageStep};
use ::tool_status::handlers::status::{StatusLineage, StatusLineageStep};
use std::sync::{mpsc, Arc};
use std::time::Duration;

#[test]
fn zut_await_lineage() {
    for (sent, expected) in [
        (None, None),
        (Some(StatusLineageRead::NotRead), Some(StatusLineage::NotRead)),
        (
            Some(StatusLineageRead::Read(vec![StatusLineageRow {
                step: LineageStep {
                    repository: "repo".into(),
                    branch: "topic".into(),
                    parent: Some("main".into()),
                    scope_digest: "scope".into(),
                },
                graphs: LineageNewest { newest: None, in_progress: None, pinned: None },
            }])),
            Some(StatusLineage::Read(vec![StatusLineageStep {
                branch: "topic".into(),
                parent: Some("main".into()),
                scope_digest: "scope".into(),
                newest: None,
                in_progress: None,
                pinned: None,
            }])),
        ),
    ] {
        let (sender, read) = mpsc::channel();
        if let Some(value) = sent {
            sender.send(value).unwrap();
        }
        let deadline = Deadline::after(Arc::new(SystemClock), Duration::ZERO);
        assert_eq!(await_lineage(&read, &deadline), expected, "{expected:?}");
    }
}
