// codechi:test rit
mod integration {
    use super::super::detect_harnesses::detect_harnesses;
    use shared::test_support::TempDir;

    #[test]
    fn zit_detects_harnesses_in_order_and_claude_json_alternative() {
        let t = TempDir::new("detect-harnesses");
        assert!(detect_harnesses(&t.path).is_empty());
        for d in [".cursor", ".codex", ".claude"] { std::fs::create_dir(t.join(d)).unwrap(); }
        assert_eq!(detect_harnesses(&t.path).iter().map(|h| h.id()).collect::<Vec<_>>(), ["claude", "codex", "cursor"]);
        std::fs::remove_dir(t.join(".claude")).unwrap();
        std::fs::write(t.join(".claude.json"), "{}").unwrap();
        assert_eq!(detect_harnesses(&t.path).iter().map(|h| h.id()).collect::<Vec<_>>(), ["claude", "codex", "cursor"]);
    }
}
