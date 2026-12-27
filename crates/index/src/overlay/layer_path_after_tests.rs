// codechi:test zut
use super::layer_path_after::layer_path_after;
use ::repo_state::fake_vcs::FakeVcs;
use ::repo_state::{temp_dir, Revision};

#[test]
fn only_left_out_paths_are_read_from_head() {
    let folder = temp_dir("layer-path-after");
    std::fs::write(folder.join("held.rs"), "disk").unwrap();
    for (path, expected, calls) in [
        ("held.rs", Some("disk"), 0),
        ("sparse.rs", Some("head"), 1),
        ("gone.rs", None, 1),
    ] {
        let vcs = FakeVcs {
            file_at_revision: Box::new(move |_, revision, requested| {
                assert_eq!(revision.0, "h2");
                assert_eq!(requested, path);
                Ok((requested == "sparse.rs").then(|| "head".into()))
            }),
            ..FakeVcs::default()
        };
        let actual = layer_path_after(&vcs, &folder, &Revision("h2".into()), path, path != "held.rs");
        assert_eq!(actual.as_deref(), expected, "{path}");
        assert_eq!(
            vcs.calls.borrow().iter().filter(|(name, _)| *name == "file_at_revision").cloned().collect::<Vec<_>>(),
            vec![("file_at_revision", folder.to_path_buf()); calls],
            "{path}"
        );
    }
}
