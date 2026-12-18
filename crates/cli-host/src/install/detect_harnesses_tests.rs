// codechi:test rit
mod integration {
    use super::super::{detect_harnesses::detect_harnesses, harness::Harness};
    use shared::test_support::TempDir;

    #[test]
    fn zit_detects_config_or_grok_on_the_supplied_path() {
        let t = TempDir::new("detect-harnesses");
        std::fs::create_dir(t.join(".cursor")).unwrap();
        std::fs::write(t.join("grok"), "").unwrap();
        assert!(detect_harnesses(&t.path, None).is_empty());
        assert_eq!(detect_harnesses(&t.path, t.path.to_str()), [Harness::Grok]);
        for dir in [".grok", ".codex", ".claude"] { std::fs::create_dir(t.join(dir)).unwrap(); }
        let all = [Harness::Claude, Harness::Codex, Harness::Grok];
        assert_eq!(detect_harnesses(&t.path, None), all);
        std::fs::remove_dir(t.join(".claude")).unwrap();
        std::fs::write(t.join(".claude.json"), "{}").unwrap();
        assert_eq!(detect_harnesses(&t.path, t.path.to_str()), all);
    }
}
