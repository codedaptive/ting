mod integration {
    #[test]
    fn the_binary_entry_routes_maintenance_arguments_to_the_same_parsers() {
        assert_eq!(cli_dispatch::run(vec!["uninit".into(), "--help".into()]), 0);
        assert_eq!(cli_dispatch::run(vec!["init".into(), "-q".into()]), 1);
        assert_eq!(cli_dispatch::run(vec!["bogus".into()]), 1);
    }
}
