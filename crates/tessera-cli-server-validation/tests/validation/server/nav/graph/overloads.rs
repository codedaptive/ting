use super::*;

pub(super) fn validation_same_file_overloads_stay_one_definition() {
    let p = &grouping();
    assert!(owner(p, |project| SymbolLookupHost::nodes_by_name(&graph_lookup::ProjectLookup(project), "convert")).len() > 1);
    for command in COMMANDS {
        let out = json(p, command, "convert", &[]);
        assert_eq!(array(&out["definitions"]).len(), 1, "{command}");
        assert!(array(&out["definitions"][0]["roots"]).len() > 1, "{command}");
        assert_eq!(out["ambiguous"], false);
        assert!(!array(&out["definitions"][0][result_key(command)]).is_empty(), "{command}");
    }
}

pub(super) fn validation_an_unknown_qualified_name_is_not_found_and_never_another_definition() {
    let p = &grouping();
    for command in COMMANDS {
        let out = text(p, command, "Missing.run", &[]);
        assert!(out.starts_with(&format!("{} Symbol \"Missing.run\" not found", G.info)), "{command}: {out}");
        assert!(!out.contains("leftOnly") && !out.contains("rightOnly"), "{command}: {out}");
    }
}

pub(super) fn validation_different_qualified_names_in_one_file_are_separate_definitions() {
    let p = &grouping();
    let out = json(p, "callees", "run", &["--file", "scopes.ts"]);
    assert_eq!(array(&out["definitions"]).len(), 2);
    for name in ["Left", "Right"] {
        let group = array(&out["definitions"])
            .iter()
            .find(|d| d["definition"]["qualifiedName"] == format!("{name}::run"))
            .unwrap_or_else(|| panic!("no {name}::run: {out}"));
        assert_eq!(names(&group["callees"]), vec![format!("{}Only", name.to_lowercase())]);
    }
    let qualified = json(p, "callees", "Left.run", &[]);
    assert_eq!(array(&qualified["definitions"]).len(), 1);
    assert_eq!(names(&qualified["callees"]), vec!["leftOnly"]);
}

#[test]
#[ignore = "waits for tools-callees-reference-kinds (held for Bob)"]
fn validation_a_definition_with_no_edges_is_listed_empty() {
    let _slot = process_slot(false);
    let _fixtures = super::super::support::Fixtures;
    let p = &grouping();
    for command in ["callers", "callees"] {
        let out = json(p, command, "quiet", &[]);
        assert_eq!(array(&out["definitions"]).len(), 2, "{command}");
        let empty = array(&out["definitions"]).iter().find(|d| d["definition"]["filePath"] == "quiet-a.js").unwrap();
        assert_eq!((&empty[command], &empty["edges"]), (&json!([]), &json!([])), "{command}");
        assert_eq!((&empty["total"], &empty["limit"], &empty["truncated"]), (&json!(0), &json!(20), &json!(false)));
        assert!(text(p, command, "quiet", &[]).contains(&format!("  (no {command})\n")), "{command}");
    }
}

pub(super) fn validation_callers_json_unions_call_sites_and_recursion_across_definitions() {
    let out = json(&grouping(), "callers", "siteTarget", &[]);
    let definitions = array(&out["definitions"]);
    assert_eq!(definitions.len(), 2);
    let a = definitions.iter().find(|d| d["definition"]["filePath"] == "a/site-target.js").unwrap();
    let b = definitions.iter().find(|d| d["definition"]["filePath"] == "b/site-target.js").unwrap();

    for (rows, expected) in [
        (&a["callers"], vec![
            ("siteCaller", "site-caller.js", json!([4, 6]), "calls", false),
            ("siteTarget", "a/site-target.js", json!([3]), "calls", true),
            ("site-caller.js", "site-caller.js", json!([1]), "imports", false),
        ]),
        (&b["callers"], vec![
            ("siteCaller", "site-caller.js", json!([5]), "calls", false),
            ("siteTarget", "a/site-target.js", json!([4]), "calls", false),
            ("site-caller.js", "site-caller.js", json!([2]), "imports", false),
            ("site-target.js", "a/site-target.js", json!([1]), "imports", false),
        ]),
        (&out["callers"], vec![
            ("siteCaller", "site-caller.js", json!([4, 5, 6]), "calls", false),
            ("siteTarget", "a/site-target.js", json!([3, 4]), "calls", true),
            ("site-caller.js", "site-caller.js", json!([1, 2]), "imports", false),
            ("site-target.js", "a/site-target.js", json!([1]), "imports", false),
        ]),
    ] {
        assert_eq!(array(rows).len(), expected.len(), "{rows}");
        for (name, path, lines, relationship, recursive) in expected {
            let row = array(rows).iter().find(|row| row["name"] == name && row["filePath"] == path)
                .unwrap_or_else(|| panic!("missing {name} in {path}: {rows}"));
            assert_eq!(row["lines"], lines, "{row}");
            assert_eq!(row["relationships"], json!([relationship]), "{row}");
            assert_eq!(row["recursive"], json!(recursive), "{row}");
            assert!(row.get("edges").is_none(), "{row}");
        }
    }
}

pub(super) fn validation_a_shared_neighbour_is_in_each_definition_and_once_in_the_union() {
    let p = &grouping();
    for (command, shared) in [("callers", "both"), ("callees", "shared")] {
        let out = json(p, command, "work", &[]);
        assert_eq!(array(&out["definitions"]).len(), 2, "{command}");
        for group in array(&out["definitions"]) {
            assert!(names(&group[command]).contains(&shared), "{command}: {group}");
        }
        assert_eq!(names(&out[command]).iter().filter(|n| **n == shared).count(), 1, "{command}");
    }
}
