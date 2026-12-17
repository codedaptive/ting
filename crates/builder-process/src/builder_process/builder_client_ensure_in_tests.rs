// codechi:test zit
use super::builder_client_test_support::assert_sends_folder;

mod integration {
    use super::*;

    #[test]
    fn ensure_in_sends_its_folder() {
        assert_sends_folder(|client, folder| {
            client.ensure_in("/x/r", None, folder);
        });
    }
}
