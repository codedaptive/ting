// codechi:test zit
use super::builder_client_test_support::answering;
use ::builder::QueuePlace;

mod integration {
    use super::*;

    #[test]
    fn sync_place_in_reads_a_running_job() {
        let client = answering(r#"{"id":1,"ok":true,"result":{"place":"running"}}"#);
        assert_eq!(client.sync_place_in("/x/r", None), Ok(Some(QueuePlace::Running)));
    }
}
