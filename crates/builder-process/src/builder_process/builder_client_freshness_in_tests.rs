// codechi:test rit
use super::apply_message::apply_message;
use super::builder_client_test_support::script;
use super::BuilderClient;
use ::builder::{BuilderFreshness, BuilderPush, BuilderToServer};

mod integration {
    use super::*;

    fn fresh(watching: bool) -> BuilderFreshness {
        BuilderFreshness { root: "/x/r".into(), watching, caught_up: true, degraded_reason: None, recovering: false, pending_files: vec![] }
    }

    // Each folder's hold has its own last push (SPEC rule 39); the folder is keyed as the builder keys it, trimmed.
    #[test]
    fn freshness_in_answers_the_last_push_for_that_folder() {
        let (mut options, _) = script("");
        options.program = "/nonexistent/tessera".into();
        let client = BuilderClient::start(options);
        assert_eq!(client.freshness_in("/x/r", Some("cg-alt")), None);
        for (folder, watching) in [(None, true), (Some("cg-alt"), false)] {
            let push = BuilderPush::Freshness { state: fresh(watching), folder: folder.map(str::to_string) };
            apply_message(&mut client.shared.lock(), BuilderToServer::Push(push));
        }
        let rows: [(Option<&str>, BuilderFreshness); 4] =
            [(None, fresh(true)), (Some(" "), fresh(true)), (Some("cg-alt"), fresh(false)), (Some(" cg-alt "), fresh(false))];
        for (folder, expected) in rows {
            assert_eq!(client.freshness_in("/x/./r", folder), Some(expected), "{folder:?}");
        }
        assert_eq!(client.freshness_in("/x/r", Some("cg-other")), None);
    }
}
