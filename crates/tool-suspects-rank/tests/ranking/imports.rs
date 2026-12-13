use super::*;

#[test]
fn swift_missing_import_requires_known_distinct_modules_in_same_language() {
    let facts = Facts::default();
    assert!(missing(row(), &facts));
    let mut r = row();
    r.caller_language = "rust".into();
    assert!(!missing(r, &facts));
    let mut r = row();
    r.caller_file = "App/main.swift".into();
    assert!(!missing(r, &facts));
    let mut r = row();
    r.target_file = "App/target.swift".into();
    assert!(!missing(r, &facts));
    let mut r = row();
    r.target_file = "Sources/A/other.swift".into();
    assert!(!missing(r, &facts));
    let mut r = row();
    r.caller_language = "python".into();
    r.target_language = "python".into();
    assert!(!missing(r, &facts));
}

#[test]
fn swift_import_prefix_and_c99_module_name_count() {
    let mut r = row();
    r.target_file = "Sources/mcp-benchmarker/file.swift".into();
    let facts = Facts {
        imports: vec!["mcp_benchmarker.Type".into()],
        ..Facts::default()
    };
    assert!(!missing(r, &facts));
    let facts = Facts {
        imports: vec!["mcp-benchmarker.Type".into()],
        ..Facts::default()
    };
    let mut r = row();
    r.target_file = "Sources/mcp-benchmarker/file.swift".into();
    assert!(missing(r, &facts));
}

fn rust_row(reference: &str) -> CandidateRow {
    let mut r = row();
    r.caller_language = "rust".into();
    r.target_language = "rust".into();
    r.caller_file = "a/src/lib.rs".into();
    r.target_file = "b/src/lib.rs".into();
    r.ref_name = Some(reference.into());
    r
}

#[test]
fn rust_import_and_qualified_reference_must_name_target_crate_exactly() {
    let mut facts = Facts {
        members: vec![("a".into(), "a".into()), ("b-pkg".into(), "b".into())],
        ..Facts::default()
    };
    assert!(missing(rust_row("f"), &facts));
    assert!(!missing(rust_row("b_pkg::f"), &facts));
    assert!(missing(rust_row("b_pkg_extra::f"), &facts));
    facts.imports = vec!["b_pkg".into()];
    assert!(!missing(rust_row("f"), &facts));
    facts.imports = vec!["b_pkg::f".into()];
    assert!(missing(rust_row("f"), &facts));
}

#[test]
fn rust_uses_the_longest_whole_directory_and_last_alias_including_the_root() {
    let facts = Facts {
        members: vec![
            ("workspace".into(), ".".into()),
            ("outer".into(), "./kit".into()),
            ("first".into(), "kit/tools".into()),
            ("inner-lib".into(), "./kit/tools".into()),
        ],
        ..Facts::default()
    };
    let mut r = rust_row("f");
    r.caller_file = "kit/src/lib.rs".into();
    r.target_file = r"kit\tools\src\lib.rs".into();
    assert!(missing(r.clone(), &facts));
    r.ref_name = Some("inner_lib::f".into());
    assert!(!missing(r.clone(), &facts));
    r.target_file = "kits/src/lib.rs".into();
    assert!(missing(r.clone(), &facts));
    r.ref_name = Some("workspace::f".into());
    assert!(!missing(r, &facts));
}
