// codechi:test zit
use super::builder_client_test_support::answering;
use crate::BuildEvent;
use ::builder::InitAnswer;
use ::index::{IndexPhase, IndexProgress};

mod integration {
    use super::*;

    #[test]
    fn init_in_with_events_delivers_queue_place_then_progress() {
        let client = answering(
            r#"{"op":"queued","request":1,"jobsAhead":4}
{"op":"progress","request":1,"progress":{"phase":"scanning","current":1,"total":0,"currentFile":"a.rs"}}
{"id":1,"ok":true,"result":{"outcome":"alreadyInitialized","root":"/x/r"}}"#,
        );
        let mut events = Vec::new();
        let answer = client.init_in_with_events("/x/r", None, &mut |event| events.push(event.clone()));
        assert_eq!(answer, Ok(InitAnswer::AlreadyInitialized { root: "/x/r".into() }));
        assert_eq!(
            events,
            vec![
                BuildEvent::Queued { jobs_ahead: 4 },
                BuildEvent::Progress(IndexProgress {
                    phase: IndexPhase::Scanning,
                    current: 1,
                    total: 0,
                    current_file: Some("a.rs".into()),
                }),
            ]
        );
    }
}
