// codechi:test zit
use super::builder_client_test_support::assert_sends_folder;

mod integration {
    use super::*;

    #[test]
    fn remove_index_in_sends_its_folder() {
        assert_sends_folder(|client, folder| {
            let _ = client.remove_index_in("/x/r", folder);
        });
    }
}
