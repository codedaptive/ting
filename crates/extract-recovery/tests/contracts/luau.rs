//! Luau fallback contracts from fork 4fdda779 and RbxUtil 31f9120f.

mod integration {
    use extract_recovery::walker_fallback;
    use extract_base_context::ExtractCancel;
    use extract_base::KernelError;
    use ::shared_model::{ExtractionResult, Language};

    const TORTURE: &str = include_str!("../../../extract-golden/tests/extract/fixtures/torture.luau");

    fn walk(path: &str, source: &str) -> ExtractionResult {
        let result = walker_fallback(path, source, Language::Luau, KernelError::Defer("defer: test".into()), &ExtractCancel::new());
        assert!(result.is_ok(), "deferred file must be walked: {path}: {result:?}");
        result.unwrap()
    }

    fn sample(path: &str, source: &str, rows: &str, count: usize) {
        let result = walk(path, source);
        let mut actual: Vec<_> = result.nodes.iter().map(|n| format!("{}\t{}\t{}\t{}\t{}", n.kind.as_str(), n.name, n.qualified_name, n.start_line, n.end_line)).collect();
        let mut expected: Vec<_> = rows.lines().map(str::to_owned).collect();
        actual.sort(); expected.sort();
        assert_eq!(expected.len(), count, "fixture rows for {path}");
        assert_eq!(actual, expected, "node rows for {path}");
    }

    macro_rules! sample_module {
        ($module:literal, $file:literal, $rows:literal, $count:expr) => {
            {
                sample(concat!("modules/", $module, "/", $file),
                    include_str!(concat!("../../../extract-golden/tests/extract/fixtures/walker_lua_luau/rbxutil/modules/", $module, "/", $file)),
                    include_str!(concat!("../../../extract-golden/tests/extract/fixtures/walker_lua_luau/expected/", $rows)), $count);
            }
        };
    }
    #[test]
    fn deferred_modules_match_the_fork() {
        sample_module!("buffer-util", "DataTypeBuffer.luau", "buffer-util__DataTypeBuffer.luau.tsv", 33);
        sample_module!("buffer-util", "Types.luau", "buffer-util__Types.luau.tsv", 4);
        sample_module!("option", "init.luau", "option__init.luau.tsv", 33);
        sample_module!("signal", "init.luau", "signal__init.luau.tsv", 21);
        sample_module!("silo", "init.luau", "silo__init.luau.tsv", 17);
        sample_module!("trove", "init.luau", "trove__init.luau.tsv", 44);
        sample_module!("typed-remote", "init.luau", "typed-remote__init.luau.tsv", 11);

    }

    fn parity(source: &str) {
        let expected = include_str!("../../../extract-golden/tests/extract/golden/torture.luau.json");
        let walker = walk("torture.luau", source);
        assert!(walker.nodes.len() >= 10);
        assert!(extract_golden::matches(&walker, &serde_json::from_str(expected).unwrap()));
    }

    #[test]
    fn parity_with_both_line_endings() { parity(TORTURE); parity(&TORTURE.replace('\n', "\r\n")); }

}
