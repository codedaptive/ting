// codechi:test zut
use super::ambient_reach::ambient_reach;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};
use std::collections::BTreeSet;

#[test]
fn ambient_reach_c_macro_rename() {
    let rows = [
        ("header", "include/sds.h", Language::C, vec!["sds", "hisds"]),
        ("source", "sds.c", Language::C, vec![]),
        ("cpp header", "include/sds.h", Language::Cpp, vec!["sds", "hisds"]),
        ("objc-detected header", "include/sds.h", Language::Objc, vec!["sds", "hisds"]),
    ];
    for (name, path, language, names) in rows {
        let mut ctx = MemoryContext::default();
        ctx.add_file(path, "\n");
        let file = node(path, NodeKind::File, path, path, path, language, 1);
        ctx.add_node(file.clone());
        let got = ambient_reach(&ctx, path, &[file.clone()], &[file], Some("#define sds hisds\n"));
        let expected: BTreeSet<String> = names.into_iter().map(str::to_owned).collect();
        assert_eq!(got.target_names, expected, "{name}: targets");
        assert_eq!(got.parked_keys, expected, "{name}: parked");
        assert!(got.unknown.is_empty(), "{name}: unknown");
    }
}
