// codechi:test rit
use super::builder_client_test_support::assert_sends_folder;
use ::builder::registry::ProjectKind;

mod integration {
    use super::*;

    #[test]
    fn register_in_sends_its_folder() {
        assert_sends_folder(|client, folder| {
            let _ = client.register_in("/x/r", "/x/b", ProjectKind::Overlay, folder);
        });
    }
}
