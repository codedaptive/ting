// codechi:test rit
//! Lua fallback contracts from fork 4fdda779 and luvit/luvit a63febcb.

mod integration {
    use crate::{extract_file, extract_language_source, walker_fallback::walker_fallback};
    use ::extract_base::{ExtractCancel, KernelError};
    use ::shared::{EdgeKind, ExtractionResult, Language, Node, NodeKind, ReferenceKind};
    use serde::Serialize;

    /// luvit deps/core.lua, with only line 227 changed from `count = count + 1` to `count += 1`.
    const CORE: &str = include_str!("../tests/extract/fixtures/walker_lua_luau/luvit/deps/core.lua");
    const CORE_ROWS: &str = include_str!("../tests/extract/fixtures/walker_lua_luau/expected/luvit__core.lua.tsv");
    const TORTURE: &str = include_str!("../tests/extract/fixtures/torture.lua");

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
    #[ignore = "reads fixtures from disk"]
    fn zit_walker_fallback_lua_luvit_core_rows() {
        let kernel = extract_file("deps/core.lua", CORE, Language::Lua);
        assert!(matches!(kernel, Err(KernelError::Defer(_))), "kernel must defer core.lua: {kernel:?}");
        let result = walk("deps/core.lua", CORE);
        let mut actual: Vec<_> = result.nodes.iter().map(|n| format!("{}\t{}\t{}\t{}\t{}", n.kind.as_str(), n.name, n.qualified_name, n.start_line, n.end_line)).collect();
        let mut expected: Vec<_> = CORE_ROWS.lines().map(|line| line.split_once('\t').unwrap().1.to_owned()).collect();
        actual.sort(); expected.sort();
        assert_eq!(expected.len(), 21);
        assert_eq!(actual, expected);
    }

    #[test]
    #[ignore = "reads fixtures from disk"]
    fn zit_walker_fallback_lua_torture_lf_parity() { parity(TORTURE); }
    #[test]
    #[ignore = "reads fixtures from disk"]
    fn zit_walker_fallback_lua_torture_crlf_parity() { parity(&TORTURE.replace('\n', "\r\n")); }

    #[test]
    #[ignore = "reads fixtures from disk"]
    fn zit_walker_fallback_lua_public_entry() {
        let result = extract_language_source("deps/core.lua", CORE, Language::Lua);
        assert!(result.is_ok(), "public entry must walk deferred Lua: {result:?}");
        assert_eq!(result.unwrap().nodes.len(), 21);
    }

    #[test]
    fn zit_walker_fallback_lua_functions() {
        let r = walk("init.lua", "\nfunction configure(opts) return opts end\nlocal function helper(x) return x * 2 end\n");
        let configure = node(&r, NodeKind::Function, "configure");
        assert_eq!(configure.language, Language::Lua);
        assert_eq!(configure.signature.as_deref(), Some("(opts)"));
        node(&r, NodeKind::Function, "helper");
    }

    #[test]
    fn zit_walker_fallback_lua_methods() {
        let r = walk("init.lua", "\nfunction M.connect(host, port) return host end\nfunction M:send(data) return self end\n");
        assert_eq!(node(&r, NodeKind::Method, "connect").qualified_name, "M::connect");
        assert_eq!(node(&r, NodeKind::Method, "send").qualified_name, "M::send");
    }

    #[test]
    fn zit_walker_fallback_lua_function_expressions() {
        let r = walk("handlers.lua", "\nlocal function helper() return 1 end\nlocal localFn = function() return helper() end\nlocal M = {\n  callbacks = {\n    onStart = function() return helper() end,\n    [\"onStop\"] = function() return helper() end,\n    [DYNAMIC] = function() return helper() end,\n  },\n}\nM.assignedFn = function() return helper() end\nM[\"bracketFn\"] = function() return helper() end\nlocalFn()\n");
        let local = node(&r, NodeKind::Function, "localFn");
        let mut callables = vec![local];
        for qualified in ["M::assignedFn", "M.callbacks::onStart", "M.callbacks::onStop", "M::bracketFn"] {
            let found = r.nodes.iter().find(|n| n.kind == NodeKind::Method && n.qualified_name == qualified);
            assert!(found.is_some(), "missing method {qualified}");
            callables.push(found.unwrap());
        }
        assert!(!r.nodes.iter().any(|n| n.name == "DYNAMIC" || (n.kind == NodeKind::Variable && n.name == "localFn")));
        for callable in callables {
            assert!(r.unresolved_references.iter().any(|x| x.from_node_id == callable.id && x.reference_kind == ReferenceKind::Edge(EdgeKind::Calls) && x.reference_name == "helper"), "missing helper call from {}", callable.qualified_name);
        }
        assert!(r.unresolved_references.iter().any(|x| x.reference_kind == ReferenceKind::Edge(EdgeKind::Calls) && x.reference_name == "localFn"));
    }

    #[test]
    fn zit_walker_fallback_lua_variables() {
        let r = walk("mod.lua", "\nlocal M = {}\nlocal count = 0\n");
        for name in ["M", "count"] { node(&r, NodeKind::Variable, name); }
    }

    #[test]
    fn zit_walker_fallback_lua_require_imports() {
        let r = walk("net.lua", "\nlocal socket = require(\"socket\")\nlocal http = require \"resty.http\"\nrequire(\"side.effect\")\n");
        for name in ["socket", "resty.http", "side.effect"] { node(&r, NodeKind::Import, name); }
        assert!(r.unresolved_references.iter().any(|x| x.reference_kind == ReferenceKind::Edge(EdgeKind::Imports) && x.reference_name == "socket"));
    }

    #[test]
    fn zit_walker_fallback_lua_sequential_parses() {
        for i in 0..8 {
            let r = walk(&format!("f{i}.lua"), &format!("local m = require(\"module.{i}\")\nreturn m\n"));
            if i == 7 { node(&r, NodeKind::Import, "module.7"); }
        }
    }

    #[test]
    fn zit_walker_fallback_lua_calls() {
        let r = walk("calls.lua", "\nlocal function helper(x) return x end\nlocal function run(y) return helper(y) end\n");
        assert!(r.unresolved_references.iter().any(|x| x.reference_kind == ReferenceKind::Edge(EdgeKind::Calls) && x.reference_name == "helper"));
    }
}
