use super::*;

#[test]
fn default_options_admit_an_exact_han_filename_and_not_a_longer_stem() {
    let dir = file_project(
        "special-han-default",
        &[("示例模块.lua", Language::Lua), ("示例模块扩展.lua", Language::Lua)],
    );
    let found = find_relevant_context(&dir.open(), "示例模块", &Default::default()).unwrap();
    assert_eq!(found.subgraph.roots, ["示例模块.lua"]);
    assert!(!found.subgraph.contains("示例模块扩展.lua"));
}

#[test]
fn a_partial_han_name_is_not_an_exact_filename() {
    let dir = file_project("special-han-partial", &[("示例模块.lua", Language::Lua)]);
    let found = find_relevant_context(&dir.open(), "示例", &Default::default()).unwrap();
    assert!(!found.subgraph.contains("示例模块.lua"));
}

#[test]
fn exact_han_stems_mixed_with_ascii_digits_and_separators_are_admitted() {
    let dir = file_project(
        "special-han-mixed",
        &[("用户Service.lua", Language::Lua), ("用户模块2.lua", Language::Lua), ("用户-登录.lua", Language::Lua)],
    );
    let project = dir.open();
    for query in ["用户Service", "用户模块2", "用户-登录"] {
        let found = find_relevant_context(&project, query, &Default::default()).unwrap();
        assert!(found.subgraph.contains(&format!("{query}.lua")), "{query}");
    }
}

#[test]
fn a_dotted_han_stem_matches_with_or_without_its_extension() {
    let dir = file_project("special-han-dotted", &[("用户.v2.lua", Language::Lua)]);
    let project = dir.open();
    for query in ["用户.v2", "用户.v2.lua"] {
        let found = find_relevant_context(&project, query, &Default::default()).unwrap();
        assert!(found.subgraph.contains("用户.v2.lua"), "{query}");
    }
}

#[test]
fn an_exact_han_stem_survives_a_large_prefix_candidate_set() {
    let noise: Vec<String> = (0..24).map(|i| format!("深度模块扩展{i}.c")).collect();
    let mut files: Vec<(&str, Language)> = noise.iter().map(|p| (p.as_str(), Language::C)).collect();
    files.push(("深度模块.svelte", Language::Svelte));
    let dir = file_project("special-han-prefix-set", &files);
    let found = find_relevant_context(&dir.open(), "深度模块", &Default::default()).unwrap();
    assert!(found.subgraph.contains("深度模块.svelte"));
}

#[test]
fn an_exact_mixed_filename_leads_under_a_one_entry_cap() {
    let nodes = [
        file_node("用户Service.lua", "用户Service.lua", Language::Lua),
        node("Service", NodeKind::Class, "Service.ts", Language::Typescript),
    ];
    let files =
        [file_record("用户Service.lua", Language::Lua, 1), file_record("Service.ts", Language::Typescript, 1)];
    let dir = TestProject::with_rows("special-han-cap", &nodes, &[], &files, false);
    let opts = FindRelevantContextOptions { search_limit: 1, ..Default::default() };
    let found = find_relevant_context(&dir.open(), "用户Service", &opts).unwrap();
    assert_eq!(found.subgraph.roots, ["用户Service.lua"]);
}

#[test]
fn default_options_admit_a_named_copybooks_declarations_and_include_sites() {
    let dir = copybook_project("special-copybook-default");
    let found = find_relevant_context(&dir.open(), "CVACT01Y", &Default::default()).unwrap();
    assert!(found.subgraph.contains("account-record"));
    assert!(found.subgraph.contains("include-updt"));
}

#[test]
fn explicit_kind_filters_also_control_file_and_copybook_matches() {
    let han = file_project("filtered-file", &[("示例模块.lua", Language::Lua)]);
    let book = copybook_project("filtered-copybook");
    for (kinds, file, include) in [
        (vec![], true, true),
        (vec![NodeKind::Function], false, false),
        (vec![NodeKind::Import], false, true),
        (vec![NodeKind::File], true, false),
    ] {
        let options = FindRelevantContextOptions { node_kinds: Some(kinds), ..Default::default() };
        let files = find_relevant_context(&han.open(), "示例模块", &options).unwrap();
        let books = find_relevant_context(&book.open(), "CVACT01Y", &options).unwrap();
        assert_eq!(files.subgraph.contains("示例模块.lua"), file);
        assert_eq!(books.subgraph.contains("include-updt"), include);
    }
}
