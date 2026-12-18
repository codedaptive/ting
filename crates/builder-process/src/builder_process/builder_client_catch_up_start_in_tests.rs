// codechi:test zit
use super::builder_client_test_support::assert_sends_folder;

mod integration {
    use super::*;

    #[test]
    fn catch_up_start_in_sends_its_folder() {
        assert_sends_folder(|client, folder| {
            let _ = client.catch_up_start_in("/x/r", folder);
        });
    }
}
