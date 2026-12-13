//! Luau fallback contracts from fork 4fdda779 and RbxUtil 31f9120f.

mod integration {
    use extract_kernel::extract_file;
    use extract_recovery::walker_fallback;
    use ::extract_base::{ExtractCancel, KernelError};
    use ::shared::{ExtractionResult, Language};
    use serde::Serialize;

    const TORTURE: &str = include_str!("../../../extract/tests/extract/fixtures/torture.luau");

    fn walk(path: &str, source: &str) -> ExtractionResult {
        let result = walker_fallback(path, source, Language::Luau, KernelError::Defer("defer: test".into()), &ExtractCancel::new());
        assert!(result.is_ok(), "deferred file must be walked: {path}: {result:?}");
        result.unwrap()
    }

    fn sample(path: &str, source: &str, rows: &str, count: usize) {
        let kernel = extract_file(path, source, Language::Luau);
        assert!(matches!(kernel, Err(KernelError::Defer(_))), "kernel must defer {path}: {kernel:?}");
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
                    include_str!(concat!("../../../extract/tests/extract/fixtures/walker_lua_luau/rbxutil/modules/", $module, "/", $file)),
                    include_str!(concat!("../../../extract/tests/extract/fixtures/walker_lua_luau/expected/", $rows)), $count);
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

    fn sorted_json<T: Serialize>(values: &[T]) -> Vec<String> {
        let mut rows: Vec<_> = values.iter().map(|v| serde_json::to_string(v).unwrap()).collect();
        rows.sort();
        rows
    }

    fn parity(source: &str) {
        let kernel = extract_file("torture.luau", source, Language::Luau);
        assert!(kernel.is_ok(), "kernel must parse torture.luau: {kernel:?}");
        let mut kernel = kernel.unwrap();
        let mut walker = walk("torture.luau", source);
        for n in kernel.nodes.iter_mut().chain(walker.nodes.iter_mut()) { n.updated_at = 0; }
        assert!(kernel.nodes.len() >= 10);
        assert_eq!(sorted_json(&walker.nodes), sorted_json(&kernel.nodes), "nodes");
        assert_eq!(sorted_json(&walker.edges), sorted_json(&kernel.edges), "edges");
        assert_eq!(sorted_json(&walker.unresolved_references), sorted_json(&kernel.unresolved_references), "references");
    }

    #[test]
    fn parity_with_both_line_endings() { parity(TORTURE); parity(&TORTURE.replace('\n', "\r\n")); }

}
