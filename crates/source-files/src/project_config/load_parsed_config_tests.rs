// codechi:test zit
use std::fs;

use super::load_parsed_config::load_parsed_config;
use super::parsed_config::ParsedConfig;
use super::project_config_test_support::{cache_lock, config_path, mtime, set_mtime, strings, write_config, TempDir};
use crate::clear_project_config_cache;

mod integration {
    use super::*;

    #[test]
    fn an_invalid_snapshot_is_cached_at_equal_mtime_and_size_until_cleared() {
        let _guard = cache_lock();
        let dir = TempDir::new("parsed-invalid-cache");
        let valid = r#"{"include":["x/"],"deprioritize":["d/"]}"#;
        write_config(&dir.path, &format!("{:<width$}", "bad", width = valid.len()));
        let pinned = mtime(&config_path(&dir.path));
        assert_eq!(load_parsed_config(&dir.path), ParsedConfig::default());
        write_config(&dir.path, valid);
        set_mtime(&config_path(&dir.path), pinned);
        assert_eq!(load_parsed_config(&dir.path), ParsedConfig::default());
        clear_project_config_cache();
        assert_eq!(load_parsed_config(&dir.path).include, strings(&["x/"]));
        assert_eq!(load_parsed_config(&dir.path).deprioritize, strings(&["d/"]));
    }

    #[test]
    fn a_size_change_at_the_same_mtime_reloads_the_config() {
        let _guard = cache_lock();
        let dir = TempDir::new("parsed-size-change");
        write_config(&dir.path, r#"{"include":["a/"]}"#);
        let pinned = mtime(&config_path(&dir.path));
        assert_eq!(load_parsed_config(&dir.path).include, strings(&["a/"]));
        write_config(&dir.path, r#"{"include":["longer/"]}"#);
        set_mtime(&config_path(&dir.path), pinned);
        assert_eq!(load_parsed_config(&dir.path).include, strings(&["longer/"]));
    }

    #[test]
    fn a_failed_stat_removes_the_stale_entry_even_if_recreated_at_the_same_time() {
        let _guard = cache_lock();
        let dir = TempDir::new("parsed-stat-failure");
        write_config(&dir.path, r#"{"include":["a/"]}"#);
        let pinned = mtime(&config_path(&dir.path));
        assert_eq!(load_parsed_config(&dir.path).include, strings(&["a/"]));
        fs::remove_file(config_path(&dir.path)).unwrap();
        assert_eq!(load_parsed_config(&dir.path), ParsedConfig::default());
        write_config(&dir.path, r#"{"include":["b/"]}"#);
        set_mtime(&config_path(&dir.path), pinned);
        assert_eq!(load_parsed_config(&dir.path).include, strings(&["b/"]));
    }
}
