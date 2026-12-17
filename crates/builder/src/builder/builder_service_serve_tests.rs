// codechi:test zit
use std::sync::mpsc;

use super::builder_test_support::service;
use super::{BuilderReply, BuilderToServer};

fn replies(sent: &[BuilderToServer]) -> Vec<BuilderReply> {
    sent.iter()
        .filter_map(|message| match message {
            BuilderToServer::Reply(reply) => Some(reply.clone()),
            BuilderToServer::Push(_) => None,
        })
        .collect()
}

mod integration {
    use super::*;

    #[test]
    fn every_line_with_an_id_is_answered_and_one_without_is_only_logged() {
        let (service, recorded) = service("serve");
        let (lines, inbox) = mpsc::channel();
        for line in [
            r#"{"id":1,"op":"caughtUp","root":"/nowhere"}"#,
            r#"{"id":2,"op":"fresh","root":"/nowhere"}"#,
            "not json",
            "{\"id\":3,\"op\":\"release\",\"root\":\"/nowhere\"}\n",
        ] {
            lines.send(line.to_string()).unwrap();
        }
        drop(lines);
        service.serve(inbox);
        let mut answered = replies(&recorded.sent.all());
        answered.sort_by_key(|reply| reply.id);
        let summary: Vec<(u64, bool)> = answered.iter().map(|reply| (reply.id, reply.ok)).collect();
        assert_eq!(summary, [(1, true), (2, false), (3, true)]);
        assert!(answered[1].error.as_deref().unwrap().starts_with("unknown builder request: "), "{:?}", answered[1]);
        assert!(recorded.logs.all().iter().any(|l| l.starts_with("unreadable builder request: ")));
    }
}
