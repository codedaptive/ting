// codechi:test zit
use super::project_config_test_support::{write_config, TempDir};
use crate::{load_project_watch, ProjectWatch};

mod integration {
    use super::*;

    #[test]
    fn watch_setting_comes_from_disk() {
        for (text, expected) in [
            (None, ProjectWatch::Absent),
            (Some(r#"{"watch":"filesystem"}"#), ProjectWatch::Filesystem),
        ] {
            let dir = TempDir::new("watch");
            if let Some(text) = text {
                write_config(&dir.path, text);
            }
            assert_eq!(load_project_watch(&dir.path), expected, "{text:?}");
        }
    }
}
