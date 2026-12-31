// codechi:test rit
//! Tests for file_parse.
// The crate's own real parser (file_parse -> crate::parse): integration.
mod integration {
    use super::super::fake_orphans_io_tests::FakeIo;
    use super::super::fake_orphans_store_tests::FakeStore;
    use super::super::file_parse::file_parse;
    use super::super::run_state::RunState;

    #[test]
    fn rit_only_enabled_languages_parse_and_find_declarations() {
        let store = FakeStore::default();
        let mut io = FakeIo::default();
        io.sources.insert("a.rs".into(), "#[test]\nfn smoke() {}\n".into());
        let mut st = RunState::new(&store, &io);
        assert!(file_parse(&mut st, "rust", "a.rs").is_none());
        st.parsed_languages.push("rust".into());
        let parsed = file_parse(&mut st, "rust", "a.rs").unwrap();
        assert_eq!(parsed.decls_at(1, None, "smoke").len(), 1);
        assert!(parsed.decls_at(1, None, "other").is_empty());
        assert!(file_parse(&mut st, "swift", "a.rs").is_none());
    }
}
