// codechi:test zit
use super::builder_test_support::service;
use super::{BuilderReply, BuilderRequest, BuilderToServer};

mod integration {
    use super::*;

    #[test]
    fn a_request_handled_on_the_callers_thread_sends_its_one_reply() {
        let (service, recorded) = service("service-handle");
        service.handle(BuilderRequest::Release { id: 9, root: "/nowhere".into(), folder: None });
        let replies: Vec<BuilderReply> = recorded
            .sent
            .all()
            .into_iter()
            .filter_map(|message| match message {
                BuilderToServer::Reply(reply) => Some(reply),
                BuilderToServer::Push(_) => None,
            })
            .collect();
        assert_eq!(replies, [BuilderReply { id: 9, ok: true, result: None, error: None, error_name: None }]);
    }
}
