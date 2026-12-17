//! Lua fallback contracts from fork 4fdda779 and luvit/luvit a63febcb.

mod integration {
    use extract_base::kernel_parse::extract_file;
    use extract_language::extract_language_source;
    use ::extract_base::KernelError;
    use ::shared_model::Language;

    /// luvit deps/core.lua, with only line 227 changed from `count = count + 1` to `count += 1`.
    const CORE: &str = include_str!("../../../extract-golden/tests/extract/fixtures/walker_lua_luau/luvit/deps/core.lua");
    const CORE_ROWS: &str = include_str!("../../../extract-golden/tests/extract/fixtures/walker_lua_luau/expected/luvit__core.lua.tsv");
    #[test]
    fn zit_walker_fallback_lua_luvit_core_rows() {
        let kernel = extract_file("deps/core.lua", CORE, Language::Lua);
        assert!(matches!(kernel, Err(KernelError::Defer(_))), "kernel must defer core.lua: {kernel:?}");
        let result = extract_language_source("deps/core.lua", CORE, Language::Lua).expect("deferred Lua");
        let mut actual: Vec<_> = result.nodes.iter().map(|n| format!("{}\t{}\t{}\t{}\t{}", n.kind.as_str(), n.name, n.qualified_name, n.start_line, n.end_line)).collect();
        let mut expected: Vec<_> = CORE_ROWS.lines().map(|line| line.split_once('\t').unwrap().1.to_owned()).collect();
        actual.sort(); expected.sort();
        assert_eq!(expected.len(), 21);
        assert_eq!(actual, expected);
    }

}
