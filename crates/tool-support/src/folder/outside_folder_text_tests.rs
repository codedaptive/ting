// codechi:test zut
use super::outside_folder_text::outside_folder_text;

#[test]
fn partial_folder_outside_text() {
    assert_eq!(outside_folder_text("outside/b.rs"), "\"outside/b.rs\" is outside this folder: the folder holds only part of the repository, and its index covers only the folder's paths.");
}
