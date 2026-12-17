// codechi:test rit
mod integration {
    use super::super::run_init;
    use crate::index_support::IndexOptions;
    use ::cli_support::ASCII_GLYPHS;
    use ::cli_support::ServeEnv;
    use ::shared::test_support::TempDir;
    use ::store::location::create_directory;
    use ::store::location::database_path;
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

    #[test]
    fn zit_home_refusal_has_the_complete_ascii_clack_frame() {
        let tmp = TempDir::new("cli-init-home-frame");
        let env = ServeEnv { home: Some(tmp.path.clone()), ..ServeEnv::default() };
        let mut out = Vec::new();
        assert_eq!(run_init(&tmp.path, &IndexOptions::default(), false, &env, &ASCII_GLYPHS,
            &mut Cursor::new(""), &mut out, &mut Vec::new()).unwrap(), 1);
        assert_eq!(String::from_utf8(out).unwrap(), format!(concat!(
            "T  Initializing Ting\n|\n",
            "x  Refusing to initialize in {} — it looks like your home directory.\n|\n",
            "•  Run this inside a specific project directory, or pass --force if you really mean to index everything under it.\n|\n",
            "—  \n\n"), tmp.path.display()));
    }
}
