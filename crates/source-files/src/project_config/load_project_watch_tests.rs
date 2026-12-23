// codechi:test zit
use super::project_config_test_support::{write_config, TempRoot};
use crate::{load_project_watch, ProjectWatch};

#[test]
#[ignore = "real temp dir"]
fn watch_setting_comes_from_disk() {
    for (text, expected) in [
        (None, ProjectWatch::Absent),
        (Some(r#"{"watch":"filesystem"}"#), ProjectWatch::Filesystem),
    ] {
        let dir = TempRoot::new("watch");
        if let Some(text) = text {
            write_config(&dir.path, text);
        }
        assert_eq!(load_project_watch(&dir.path), expected, "{text:?}");
    }
}
