// codechi:test rit
use super::context_retrieval_fixture::context_retrieval_fixture;
use super::*;
use ::shared::Edge;
use ::shared::EdgeKind;
use ::shared::FileRecord;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;
use ::tool_support::project::test_project::file_record;
use ::tool_support::project::test_project::node;
use ::tool_support::project::test_project::TestProject;

// The special channel (exact Han filenames, named COBOL copybooks) through the public entry point. The fork reads an
// unset node-kind option as no restriction on these channels, a non-empty list as a restriction, and an empty list as
// no restriction. Default options leave the kind option unset: ordinary retrieval uses high-value kinds, while both
// special channels remain available. Explicitly supplying that same high-value list excludes File and Import.

#[test]
fn rit_ordinary_queries_do_not_invent_special_entries() {
    let d = context_retrieval_fixture("ctx-special-channel");
    let s = context_special_matches(&d.open(), "AlphaService", None).unwrap();
    assert!(s.files.is_empty());
    assert!(s.copybooks.is_empty());
    assert!(s.members.is_empty());
}

#[test]
fn rit_default_options_admit_an_exact_han_filename_and_not_a_longer_stem() {
    let dir = file_project(
        "special-han-default",
        &[
            ("示例模块.lua", Language::Lua),
            ("示例模块扩展.lua", Language::Lua),
        ],
    );
    let found = find_relevant_context(&dir.open(), "示例模块", &Default::default()).unwrap();
    assert_eq!(found.subgraph.roots, ["示例模块.lua"]);
    assert!(!found.subgraph.contains("示例模块扩展.lua"));
}

#[test]
fn rit_a_partial_han_name_is_not_an_exact_filename() {
    let dir = file_project("special-han-partial", &[("示例模块.lua", Language::Lua)]);
    let found = find_relevant_context(&dir.open(), "示例", &Default::default()).unwrap();
    assert!(!found.subgraph.contains("示例模块.lua"));
}

#[test]
fn rit_exact_han_stems_mixed_with_ascii_digits_and_separators_are_admitted() {
    let dir = file_project(
        "special-han-mixed",
        &[
            ("用户Service.lua", Language::Lua),
            ("用户模块2.lua", Language::Lua),
            ("用户-登录.lua", Language::Lua),
        ],
    );
    let project = dir.open();
    for query in ["用户Service", "用户模块2", "用户-登录"] {
        let found = find_relevant_context(&project, query, &Default::default()).unwrap();
        assert!(found.subgraph.contains(&format!("{query}.lua")), "{query}");
    }
}

#[test]
fn rit_a_dotted_han_stem_matches_with_or_without_its_extension() {
    let dir = file_project("special-han-dotted", &[("用户.v2.lua", Language::Lua)]);
    let project = dir.open();
    for query in ["用户.v2", "用户.v2.lua"] {
        let found = find_relevant_context(&project, query, &Default::default()).unwrap();
        assert!(found.subgraph.contains("用户.v2.lua"), "{query}");
    }
}

#[test]
fn rit_an_exact_han_stem_survives_a_large_prefix_candidate_set() {
    let noise: Vec<String> = (0..24).map(|i| format!("深度模块扩展{i}.c")).collect();
    let mut files: Vec<(&str, Language)> =
        noise.iter().map(|p| (p.as_str(), Language::C)).collect();
    files.push(("深度模块.svelte", Language::Svelte));
    let dir = file_project("special-han-prefix-set", &files);
    let found = find_relevant_context(&dir.open(), "深度模块", &Default::default()).unwrap();
    assert!(found.subgraph.contains("深度模块.svelte"));
}

#[test]
fn rit_an_exact_mixed_filename_leads_under_a_one_entry_cap() {
    let nodes = [
        file_node("用户Service.lua", "用户Service.lua", Language::Lua),
        node(
            "Service",
            NodeKind::Class,
            "Service.ts",
            Language::Typescript,
        ),
    ];
    let files = [
        file_record("用户Service.lua", Language::Lua, 1),
        file_record("Service.ts", Language::Typescript, 1),
    ];
    let dir = TestProject::with_rows("special-han-cap", &nodes, &[], &files, false);
    let opts = FindRelevantContextOptions {
        search_limit: 1,
        ..Default::default()
    };
    let found = find_relevant_context(&dir.open(), "用户Service", &opts).unwrap();
    assert_eq!(found.subgraph.roots, ["用户Service.lua"]);
}

#[test]
fn rit_default_options_admit_a_named_copybooks_declarations_and_include_sites() {
    let dir = copybook_project("special-copybook-default");
    let found = find_relevant_context(&dir.open(), "CVACT01Y", &Default::default()).unwrap();
    assert!(found.subgraph.contains("account-record"));
    assert!(found.subgraph.contains("include-updt"));
}

#[test]
fn rit_an_empty_node_kinds_list_restricts_nothing() {
    let han = file_project("special-empty-han", &[("示例模块.lua", Language::Lua)]);
    let copybook = copybook_project("special-empty-copybook");
    let opts = FindRelevantContextOptions {
        node_kinds: Some(Vec::new()),
        ..Default::default()
    };
    let found = find_relevant_context(&han.open(), "示例模块", &opts).unwrap();
    assert!(found.subgraph.contains("示例模块.lua"));
    let found = find_relevant_context(&copybook.open(), "CVACT01Y", &opts).unwrap();
    assert!(found.subgraph.contains("include-updt"));
}

#[test]
fn rit_an_explicit_function_filter_keeps_an_exact_han_filename_out() {
    let dir = file_project("special-han-function", &[("示例模块.lua", Language::Lua)]);
    let opts = FindRelevantContextOptions {
        node_kinds: Some(vec![NodeKind::Function]),
        ..Default::default()
    };
    let found = find_relevant_context(&dir.open(), "示例模块", &opts).unwrap();
    assert!(!found.subgraph.contains("示例模块.lua"));
}

#[test]
fn rit_an_explicit_function_filter_leaves_a_named_copybook_out() {
    let dir = copybook_project("special-copybook-function");
    let opts = FindRelevantContextOptions {
        node_kinds: Some(vec![NodeKind::Function]),
        ..Default::default()
    };
    let found = find_relevant_context(&dir.open(), "CVACT01Y", &opts).unwrap();
    assert!(!found.subgraph.contains("include-updt"));
    assert!(!found.subgraph.contains("account-record"));
}

#[test]
fn rit_an_explicit_file_filter_admits_an_exact_han_filename() {
    let dir = file_project("special-han-file", &[("示例模块.lua", Language::Lua)]);
    let opts = FindRelevantContextOptions {
        node_kinds: Some(vec![NodeKind::File]),
        ..Default::default()
    };
    let found = find_relevant_context(&dir.open(), "示例模块", &opts).unwrap();
    assert!(found.subgraph.contains("示例模块.lua"));
}

#[test]
fn rit_an_explicit_file_filter_leaves_a_named_copybook_out() {
    let dir = copybook_project("special-copybook-file");
    let opts = FindRelevantContextOptions {
        node_kinds: Some(vec![NodeKind::File]),
        ..Default::default()
    };
    let found = find_relevant_context(&dir.open(), "CVACT01Y", &opts).unwrap();
    assert!(!found.subgraph.contains("include-updt"));
    assert!(!found.subgraph.contains("account-record"));
}

#[test]
fn rit_an_explicit_import_filter_keeps_an_exact_han_filename_out() {
    let dir = file_project("special-han-import", &[("示例模块.lua", Language::Lua)]);
    let opts = FindRelevantContextOptions {
        node_kinds: Some(vec![NodeKind::Import]),
        ..Default::default()
    };
    let found = find_relevant_context(&dir.open(), "示例模块", &opts).unwrap();
    assert!(!found.subgraph.contains("示例模块.lua"));
}

#[test]
fn rit_an_explicit_import_filter_admits_the_copybook_include() {
    let dir = copybook_project("special-copybook-import");
    let opts = FindRelevantContextOptions {
        node_kinds: Some(vec![NodeKind::Import]),
        ..Default::default()
    };
    let found = find_relevant_context(&dir.open(), "CVACT01Y", &opts).unwrap();
    assert!(found.subgraph.contains("include-updt"));
}

#[test]
fn rit_an_explicit_default_kind_list_does_not_mean_the_option_was_unset() {
    let han = file_project(
        "special-explicit-default-han",
        &[("示例模块.lua", Language::Lua)],
    );
    let copybook = copybook_project("special-explicit-default-copybook");
    let opts = FindRelevantContextOptions {
        node_kinds: Some(
            FindRelevantContextOptions::default()
                .ordinary_node_kinds()
                .to_vec(),
        ),
        ..Default::default()
    };
    let found = find_relevant_context(&han.open(), "示例模块", &opts).unwrap();
    assert!(!found.subgraph.contains("示例模块.lua"));
    let found = find_relevant_context(&copybook.open(), "CVACT01Y", &opts).unwrap();
    assert!(!found.subgraph.contains("include-updt"));
    assert!(!found.subgraph.contains("account-record"));
}

#[test]
fn rit_a_disallowed_copybook_does_not_exclude_its_member_from_text_search() {
    let copybook = copybook_project("special-excluded-member");
    let found =
        context_special_matches(&copybook.open(), "CVACT01Y", Some(&[NodeKind::Function])).unwrap();
    assert!(found.copybooks.is_empty());
    assert!(found.members.is_empty());
}

/// A File node named by its basename, as the indexer writes it, with the path as its id.
fn file_node(id: &str, path: &str, language: Language) -> Node {
    let name = path.rsplit('/').next().unwrap();
    Node {
        name: name.into(),
        ..node(id, NodeKind::File, path, language)
    }
}

/// A project of one File row per `(path, language)`, the path as the node id.
fn file_project(label: &str, files: &[(&str, Language)]) -> TestProject {
    let nodes: Vec<Node> = files
        .iter()
        .map(|&(path, language)| file_node(path, path, language))
        .collect();
    let records: Vec<FileRecord> = files
        .iter()
        .map(|&(path, language)| file_record(path, language, 1))
        .collect();
    TestProject::with_rows(label, &nodes, &[], &records, false)
}

/// `cpy/CVACT01Y.cpy` holding one record declaration, and one program that includes it.
fn copybook_project(label: &str) -> TestProject {
    let nodes = [
        file_node("cpy/CVACT01Y.cpy", "cpy/CVACT01Y.cpy", Language::Cobol),
        Node {
            name: "ACCOUNT-RECORD".into(),
            ..node(
                "account-record",
                NodeKind::Variable,
                "cpy/CVACT01Y.cpy",
                Language::Cobol,
            )
        },
        file_node("cbl/ACCTUPDT.cbl", "cbl/ACCTUPDT.cbl", Language::Cobol),
        Node {
            name: "CVACT01Y".into(),
            ..node(
                "include-updt",
                NodeKind::Import,
                "cbl/ACCTUPDT.cbl",
                Language::Cobol,
            )
        },
    ];
    let edges = [Edge {
        source: "cpy/CVACT01Y.cpy".into(),
        target: "account-record".into(),
        kind: EdgeKind::Contains,
        metadata: None,
        line: None,
        column: None,
        provenance: None,
    }];
    let files = [
        file_record("cpy/CVACT01Y.cpy", Language::Cobol, 2),
        file_record("cbl/ACCTUPDT.cbl", Language::Cobol, 2),
    ];
    TestProject::with_rows(label, &nodes, &edges, &files, false)
}
