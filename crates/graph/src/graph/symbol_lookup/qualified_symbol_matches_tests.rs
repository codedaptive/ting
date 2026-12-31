// codechi:test zit
//! `qualified_symbol_matches`: symbol-lookup-go-packages.test.ts "finds a definition the full-text search ranks
//! below its cut".

use ::shared::Language;
use ::shared::NodeKind as K;
use crate::graph::symbol_lookup::qualified_symbol_matches;
use crate::graph::test_support::node;
use crate::graph::test_support::FakeLookupHost;

#[test]
fn falls_back_to_the_exact_name_index_when_the_search_misses() {
    let go = Language::Go;
    let default = node(
        "default",
        K::Function,
        "Default",
        "Default",
        "binding/binding.go",
        go,
        7,
    );
    let decoy_file = node(
        "file:dv",
        K::File,
        "default_validator.go",
        "default_validator.go",
        "binding/default_validator.go",
        go,
        1,
    );
    let decoy = node(
        "dv",
        K::Struct,
        "defaultValidator",
        "defaultValidator",
        "binding/default_validator.go",
        go,
        3,
    );
    let mut host = FakeLookupHost::new(vec![default, decoy_file.clone(), decoy.clone()]);
    host.search_override = vec![("binding.Default".into(), vec![decoy_file, decoy])];
    let got: Vec<String> = qualified_symbol_matches(&host, "binding.Default", None)
        .into_iter()
        .map(|n| n.id)
        .collect();
    assert_eq!(got, ["default"]);
}

#[test]
fn keeps_the_search_rank_when_the_search_finds_it() {
    let rs = Language::Rust;
    let a = node(
        "a",
        K::Function,
        "run",
        "run",
        "src/x/stage_apply.rs",
        rs,
        1,
    );
    let b = node(
        "b",
        K::Function,
        "run",
        "run",
        "src/y/stage_apply.rs",
        rs,
        1,
    );
    let mut host = FakeLookupHost::new(vec![a.clone(), b.clone()]);
    // `stage_apply::run` finds nothing (search strips colons), so the bare tail is searched.
    host.search_override = vec![
        ("stage_apply::run".into(), vec![]),
        ("run".into(), vec![b, a]),
    ];
    let got: Vec<String> = qualified_symbol_matches(&host, "stage_apply::run", None)
        .into_iter()
        .map(|n| n.id)
        .collect();
    assert_eq!(got, ["b", "a"]);
}
