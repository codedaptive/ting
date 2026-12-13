//! Lua fallback contracts from fork 4fdda779 and luvit/luvit a63febcb.

mod integration {
    use extract_kernel::extract_file;
    use extract_language::extract_language_source;
    use extract_recovery::walker_fallback;
    use ::extract_base::{ExtractCancel, KernelError};
    use ::shared::{ExtractionResult, Language, Node, NodeKind};
    use serde::Serialize;

    /// luvit deps/core.lua, with only line 227 changed from `count = count + 1` to `count += 1`.
    const CORE: &str = include_str!("../../../extract/tests/extract/fixtures/walker_lua_luau/luvit/deps/core.lua");
    const CORE_ROWS: &str = include_str!("../../../extract/tests/extract/fixtures/walker_lua_luau/expected/luvit__core.lua.tsv");
    const TORTURE: &str = include_str!("../../../extract/tests/extract/fixtures/torture.lua");

    fn walk(path: &str, source: &str) -> ExtractionResult {
        let result = walker_fallback(path, source, Language::Lua, KernelError::Defer("defer: test".into()), &ExtractCancel::new());
        assert!(result.is_ok(), "deferred file must be walked: {path}: {result:?}");
        result.unwrap()
    }

    fn node<'a>(result: &'a ExtractionResult, kind: NodeKind, name: &str) -> &'a Node {
        let found = result.nodes.iter().find(|n| n.kind == kind && n.name == name);
        assert!(found.is_some(), "missing {kind:?} {name}");
        found.unwrap()
    }

    fn sorted_json<T: Serialize>(values: &[T]) -> Vec<String> {
        let mut rows: Vec<_> = values.iter().map(|v| serde_json::to_string(v).unwrap()).collect();
        rows.sort();
        rows
    }

    fn parity(source: &str) {
        let kernel = extract_file("torture.lua", source, Language::Lua);
        assert!(kernel.is_ok(), "kernel must parse torture.lua: {kernel:?}");
        let mut kernel = kernel.unwrap();
        let mut walker = walk("torture.lua", source);
        for n in kernel.nodes.iter_mut().chain(walker.nodes.iter_mut()) { n.updated_at = 0; }
        assert!(kernel.nodes.len() >= 20);
        assert_eq!(sorted_json(&walker.nodes), sorted_json(&kernel.nodes), "nodes");
        assert_eq!(sorted_json(&walker.edges), sorted_json(&kernel.edges), "edges");
        assert_eq!(sorted_json(&walker.unresolved_references), sorted_json(&kernel.unresolved_references), "references");
    }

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

    #[test]
    fn parity_with_both_line_endings() { parity(TORTURE); parity(&TORTURE.replace('\n', "\r\n")); }

    #[test]
    fn zit_walker_fallback_lua_sequential_parses() {
        for i in 0..8 {
            let r = walk(&format!("f{i}.lua"), &format!("local m = require(\"module.{i}\")\nreturn m\n"));
            if i == 7 { node(&r, NodeKind::Import, "module.7"); }
        }
    }

}
