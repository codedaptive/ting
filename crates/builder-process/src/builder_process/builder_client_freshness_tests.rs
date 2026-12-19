// codechi:test rit
use super::builder_client_test_support::{script, ANSWERING};
use super::BuilderClient;
use ::builder::BuilderFreshness;

mod integration {
    use super::*;

    #[test]
    fn the_last_push_for_a_root_however_it_is_spelled() {
        let (options, _) = script(ANSWERING);
        let client = BuilderClient::start(options);
        assert_eq!(client.freshness("/x/r"), None);
        client.ensure("/x/r", None);
        let expected = BuilderFreshness {
            root: "/x/r".into(),
            watching: true,
            caught_up: false,
            degraded_reason: None,
            recovering: false,
            pending_files: Vec::new(),
        };
        assert_eq!(client.freshness("/x/r"), Some(expected.clone()));
        assert_eq!(client.freshness("/x/./r"), Some(expected));
    }
}
