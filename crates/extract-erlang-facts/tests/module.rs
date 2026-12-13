use extract_base::tree_sitter::WalkSource;
use extract_erlang_facts::read_module_facts;

fn with_root<T>(source: &str, f: impl FnOnce(::tree_sitter::Node) -> T) -> T {
    let mut parser = ::tree_sitter::Parser::new();
    parser.set_language(&tree_sitter_erlang::LANGUAGE.into()).unwrap();
    let tree = parser.parse(source, None).unwrap();
    f(tree.root_node())
}

#[test]
fn a_shallow_scan_reads_quoted_exports_and_both_static_server_macro_shapes() {
    let source = "-module(m). -export(['quoted'/2]). -define(SELF, ?MODULE). -define(OTHER, remote).";
    with_root(source, |root| {
        let facts = read_module_facts(root, &WalkSource::utf8(source), "src/m.erl");
        assert!(facts.exports.contains("quoted/2"));
        assert_eq!(facts.server_macros.get("SELF").map(String::as_str), Some("m"));
        assert_eq!(facts.server_macros.get("OTHER").map(String::as_str), Some("remote"));
        assert!(!facts.export_all);
    });
}

#[test]
fn module_definitions_win_in_both_orders_and_later_atoms_replace_earlier_ones() {
    for defs in ["-define(S, ?MODULE). -define(S, other).", "-define(S, other). -define(S, ?MODULE)."] {
        let source = format!("-module(different). -compile(export_all). {defs} -define(A, old). -define(A, new).");
        with_root(&source, |root| {
            let facts = read_module_facts(root, &WalkSource::utf8(&source), "src/m.erl");
            assert!(facts.export_all);
            assert_eq!(facts.server_macros["S"], "m");
            assert_eq!(facts.server_macros["A"], "new");
        });
    }
}
