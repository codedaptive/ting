// codechi:test zit
use super::builder_client_test_support::assert_sends_folder;

mod integration {
    use super::*;

    #[test]
    fn caught_up_in_sends_its_folder() {
        assert_sends_folder(|client, folder| {
            client.caught_up_in("/x/r", folder);
        });
    }
}
