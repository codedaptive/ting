mod integration {
    use cli_index_actions::run_init;
    use cli_index_progress::IndexOptions;
    use ::cli_support_terminal::ASCII_GLYPHS;
    use ::cli_support_server::ServeEnv;
    use ::shared::test_support::TempDir;
    use ::store_location::create_directory;
    use ::store_location::database_path;
    use std::io::Cursor;

    #[test]
    fn zit_unsafe_refusal_precedes_creating_a_data_directory() {
        let tmp = TempDir::new("cli-init-home");
        let env = ServeEnv { home: Some(tmp.path.clone()), ..ServeEnv::default() };
        let mut out = Vec::new();
        assert_eq!(run_init(&tmp.path, &IndexOptions::default(), false, &env, &ASCII_GLYPHS,
            &mut Cursor::new(""), &mut out, &mut Vec::new()).unwrap(), 1);
        assert!(String::from_utf8(out).unwrap().contains("your home directory"));
        assert!(!database_path(&tmp.path).exists());
        assert!(create_directory(&tmp.path).is_ok());
    }

}
