// codechi:test zut
use super::ambient_reach::ambient_reach;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};
use std::collections::BTreeSet;

#[test]
fn ambient_reach_cpp_aliases() {
    let rows = [
        ("namespace alias", "a.cpp", Language::Cpp, "namespace fs = lib::files;\n", BTreeSet::from([Language::C, Language::Cpp])),
        ("block comment alias", "a.h", Language::Objc, "/*\nnamespace fs = lib::files;\n*/\n", BTreeSet::from([Language::C, Language::Cpp])),
        ("using namespace", "a.cpp", Language::Cpp, "using namespace lib;\n", BTreeSet::new()),
        ("using declaration", "a.cpp", Language::Cpp, "using lib::X;\n", BTreeSet::new()),
    ];
    for (name, path, language, new, unknown) in rows {
        let mut ctx = MemoryContext::default();
        ctx.add_file(path, new);
        let file = node("file", NodeKind::File, path, path, path, language, 1);
        ctx.add_node(file.clone());
        ctx.add_node(node("Reader", NodeKind::Class, "Reader", "lib::files::Reader", "reader.h", Language::Cpp, 1));
        let got = ambient_reach(&ctx, path, &[file.clone()], &[file], Some(""));
        assert!(got.target_names.is_empty(), "{name}: targets");
        assert!(got.parked_keys.is_empty(), "{name}: parked");
        assert_eq!(got.unknown, unknown, "{name}: unknown");
    }
}
