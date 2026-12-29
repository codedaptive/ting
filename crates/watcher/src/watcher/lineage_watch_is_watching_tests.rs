// codechi:test zit
use super::LineageWatch;
use ::repo_state::git::temp_dir;

#[test]
fn lineage_watch_is_watching_only_when_a_path_can_be_watched() {
    let dir = temp_dir("lineage-is-watching");
    for (case, path, expected) in [
        ("existing", dir.to_path_buf(), true),
        ("missing", dir.join("missing/x"), false),
    ] {
        let watch = LineageWatch::start(&[path], || {}).unwrap();
        assert_eq!(watch.is_watching(), expected, "{case}");
    }
}
