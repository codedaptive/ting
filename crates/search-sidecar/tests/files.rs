//! The server spec puts all three files beside the index under the ccting name.
use search_sidecar::{base_path, delta_path, search_sidecar_path};
use std::path::Path;

#[test]
fn tier_files_travel_with_the_index() {
    for dir in [Path::new(""), Path::new("repo/.ccting")] {
        let sidecar = search_sidecar_path(&dir.join("ccting.db"));
        assert_eq!(sidecar, dir.join("ccting-search.db"));
        assert_eq!(delta_path(&sidecar), dir.join("ccting-search-delta.db"));
        assert_eq!(
            base_path(&sidecar, 42),
            dir.join("ccting-search-base-42.db")
        );
    }
}
