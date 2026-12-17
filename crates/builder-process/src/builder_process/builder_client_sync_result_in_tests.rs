// codechi:test zit
use super::builder_client_test_support::assert_sends_folder;

mod integration {
    use super::*;

    #[test]
    fn sync_result_in_sends_its_folder() {
        assert_sends_folder(|client, folder| {
            let _ = client.sync_result_in("/x/r", folder);
        });
    }
}
