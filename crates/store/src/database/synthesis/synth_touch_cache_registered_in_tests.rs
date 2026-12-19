use super::SynthTouchCache;

#[test]
fn registered_in_matches_only_the_path_followed_by_a_colon() {
    let cache = SynthTouchCache {
        endpoints: Default::default(),
        registered_sites: vec!["a:".into(), "src/wire.rs:12".into(), "z;".into()],
    };
    for (path, expected) in [("a", true), ("src/wire.rs", true), ("src/wire", false), ("z", false), ("zz", false)] {
        assert_eq!(cache.registered_in(path), expected, "{path}");
    }
}
