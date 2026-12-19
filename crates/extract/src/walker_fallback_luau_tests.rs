// codechi:test rit
//! Luau fallback contracts from fork 4fdda779 and RbxUtil 31f9120f.

mod integration {
    use crate::{extract_file, walker_fallback::walker_fallback};
    use ::extract_base::{ExtractCancel, KernelError};
    use ::shared::{ExtractionResult, Language, Node, NodeKind};
    use serde::Serialize;

    const TORTURE: &str = include_str!("../tests/extract/fixtures/torture.luau");

    fn walk(path: &str, source: &str) -> ExtractionResult {
        let result = walker_fallback(path, source, Language::Luau, KernelError::Defer("defer: test".into()), &ExtractCancel::new());
        assert!(result.is_ok(), "deferred file must be walked: {path}: {result:?}");
        result.unwrap()
    }

    fn node<'a>(result: &'a ExtractionResult, kind: NodeKind, name: &str) -> &'a Node {
        let found = result.nodes.iter().find(|n| n.kind == kind && n.name == name);
        assert!(found.is_some(), "missing {kind:?} {name}");
        found.unwrap()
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

    macro_rules! fixture_test {
        ($test:ident, $module:literal, $file:literal, $rows:literal, $count:expr) => {
            #[test]
            #[ignore = "reads fixtures from disk"]
            fn $test() {
                sample(concat!("modules/", $module, "/", $file),
                    include_str!(concat!("../tests/extract/fixtures/walker_lua_luau/rbxutil/modules/", $module, "/", $file)),
                    include_str!(concat!("../tests/extract/fixtures/walker_lua_luau/expected/", $rows)), $count);
            }
        };
    }
    fixture_test!(zit_walker_fallback_luau_buffer_data, "buffer-util", "DataTypeBuffer.luau", "buffer-util__DataTypeBuffer.luau.tsv", 33);
    fixture_test!(zit_walker_fallback_luau_buffer_types, "buffer-util", "Types.luau", "buffer-util__Types.luau.tsv", 4);
    fixture_test!(zit_walker_fallback_luau_option, "option", "init.luau", "option__init.luau.tsv", 33);
    fixture_test!(zit_walker_fallback_luau_signal, "signal", "init.luau", "signal__init.luau.tsv", 21);
    fixture_test!(zit_walker_fallback_luau_silo, "silo", "init.luau", "silo__init.luau.tsv", 17);
    fixture_test!(zit_walker_fallback_luau_trove, "trove", "init.luau", "trove__init.luau.tsv", 44);
    fixture_test!(zit_walker_fallback_luau_typed_remote, "typed-remote", "init.luau", "typed-remote__init.luau.tsv", 11);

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
    #[ignore = "reads fixtures from disk"]
    fn zit_walker_fallback_luau_torture_lf_parity() { parity(TORTURE); }
    #[test]
    #[ignore = "reads fixtures from disk"]
    fn zit_walker_fallback_luau_torture_crlf_parity() { parity(&TORTURE.replace('\n', "\r\n")); }

    #[test]
    fn zit_walker_fallback_luau_type_aliases() {
        let r = walk("types.luau", "\nexport type Vector = { x: number, y: number }\ntype Handler = (msg: string) -> boolean\n");
        assert_eq!(node(&r, NodeKind::TypeAlias, "Vector").is_exported, Some(true));
        assert_eq!(node(&r, NodeKind::TypeAlias, "Handler").is_exported, Some(false));
    }

    #[test]
    fn zit_walker_fallback_luau_typed_functions_and_methods() {
        let r = walk("client.luau", "\nfunction configure(opts: { debug: boolean }): boolean\n\treturn opts.debug\nend\nfunction Client:fetch(path: string): Response\n\treturn path\nend\n");
        let configure = node(&r, NodeKind::Function, "configure");
        assert_eq!(configure.language, Language::Luau);
        assert_eq!(configure.signature.as_deref(), Some("(opts: { debug: boolean }): boolean"));
        assert_eq!(node(&r, NodeKind::Method, "fetch").qualified_name, "Client::fetch");
    }

    #[test]
    fn zit_walker_fallback_luau_imports_and_variables() {
        let r = walk("mod.luau", "\nlocal http = require(\"http\")\nlocal Signal = require(script.Parent.Signal)\nlocal count = 0\n");
        for name in ["http", "Signal"] { node(&r, NodeKind::Import, name); }
        node(&r, NodeKind::Variable, "count");
    }
}
