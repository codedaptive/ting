// codechi:test rit
//! `defined_by_includer`.

use std::collections::HashSet;
use std::rc::Rc;

use super::defined_by_includer::defined_by_includer;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

type Candidate = (&'static str, NodeKind, &'static str, &'static str, &'static str, Language);

const KVSTORE: &[Candidate] = &[
    ("kvstore", NodeKind::Struct, "_kvstore", "_kvstore", "src/kvstore.c", Language::C),
];
const AMBIGUOUS: &[Candidate] = &[
    ("kvstore", NodeKind::Struct, "_kvstore", "_kvstore", "src/kvstore.c", Language::C),
    ("other", NodeKind::Struct, "_kvstore", "_kvstore", "src/other.c", Language::C),
];
const ALIAS: &[Candidate] = &[
    ("alias", NodeKind::TypeAlias, "_kvstore", "_kvstore", "src/kvstore.c", Language::C),
];
const PYTHON: &[Candidate] = &[
    ("python", NodeKind::Class, "_kvstore", "_kvstore", "src/kvstore.c", Language::Python),
];
const NAMESPACE: &[Candidate] = &[
    ("ns-t", NodeKind::Struct, "T", "ns::T", "src/types.cc", Language::Cpp),
];

fn u3_contract_includer(
    candidates: &[Candidate], path: &str, scope: &str, includers: &[&str], expected: Option<&str>,
) {
    let mut ctx = MemoryContext::default();
    ctx.add_node(node("holder", NodeKind::Struct, "Owner", "Owner", "src/kvstore.h", Language::C, 1));
    for (id, kind, name, qualified, file, language) in candidates {
        ctx.add_node(node(id, kind.clone(), name, qualified, file, language.clone(), 1));
    }
    let includers: HashSet<String> = includers.iter().map(|s| (*s).to_owned()).collect();
    let actual = defined_by_includer(path, scope, &ctx, || Rc::new(includers));
    assert_eq!(actual.as_ref().map(|n| n.id.as_str()), expected);
}

// Rust's test harness reports each table row independently.
macro_rules! includer_cases {
    ($( $case:ident: ($candidates:expr, $path:expr, $scope:expr, $includers:expr, $expected:expr) ),+ $(,)?) => {
        $(#[test] fn $case() { u3_contract_includer($candidates, $path, $scope, $includers, $expected); })+
    };
}

includer_cases! {
    u3_contract_includer_kvstore: (KVSTORE, "_kvstore", "", &["src/kvstore.c"], Some("kvstore")),
    u3_contract_includer_empty: (KVSTORE, "_kvstore", "", &[], None),
    u3_contract_includer_other_file: (KVSTORE, "_kvstore", "", &["src/other.c"], None),
    u3_contract_includer_ambiguous: (AMBIGUOUS, "_kvstore", "", &["src/kvstore.c", "src/other.c"], None),
    u3_contract_includer_alias: (ALIAS, "_kvstore", "", &["src/kvstore.c"], None),
    u3_contract_includer_python: (PYTHON, "_kvstore", "", &["src/kvstore.c"], None),
    u3_contract_includer_namespace: (NAMESPACE, "T", "ns", &["src/types.cc"], Some("ns-t")),
    u3_contract_includer_outer_scope: (NAMESPACE, "T", "ns::inner", &["src/types.cc"], Some("ns-t")),
    u3_contract_includer_global_scope: (NAMESPACE, "T", "", &["src/types.cc"], None),
    u3_contract_includer_qualified: (NAMESPACE, "ns::T", "", &["src/types.cc"], Some("ns-t")),
}
