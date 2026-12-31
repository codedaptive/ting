// codechi:test rit
use super::test_project::{file_record, node, TestProject};
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;
use ::store::location::database_path;
use ::store::Store;

fn with_text(id: &str, name: &str, docstring: &str, kind: NodeKind) -> Node {
    Node {
        name: name.into(),
        docstring: Some(docstring.into()),
        ..node(id, kind, "src/a.rs", Language::Rust)
    }
}

fn ids(found: Option<Vec<Node>>) -> Vec<String> {
    let mut ids: Vec<String> = found
        .expect("the sidecar is open")
        .into_iter()
        .map(|n| n.id)
        .collect();
    ids.sort();
    ids
}

#[test]
fn without_a_sidecar_the_answer_is_unavailable_not_an_empty_list() {
    let dir = TestProject::with_rows(
        "probe-no-sidecar",
        &[with_text("f1", "parse_config", "loads the file", NodeKind::Function)],
        &[],
        &[],
        false,
    );
    assert!(dir.open().indexed_word_matches("pars", false, 5).unwrap().is_none());
}

#[test]
fn a_blank_text_or_a_zero_limit_asks_for_nothing() {
    let dir = TestProject::with_rows(
        "probe-blank",
        &[with_text("f1", "parse_config", "", NodeKind::Function)],
        &[],
        &[],
        true,
    );
    let project = dir.open();
    assert!(ids(project.indexed_word_matches("  ", false, 5).unwrap()).is_empty());
    assert!(ids(project.indexed_word_matches("pars", false, 0).unwrap()).is_empty());
}

#[test]
fn rit_a_prefix_matches_name_and_docstring_columns_and_name_only_keeps_the_name() {
    let dir = TestProject::with_rows(
        "probe-columns",
        &[
            with_text("f1", "parse_config", "loads the file", NodeKind::Function),
            with_text("f2", "render", "parsing rules", NodeKind::Function),
        ],
        &[],
        &[],
        true,
    );
    let project = dir.open();
    assert_eq!(ids(project.indexed_word_matches("pars", false, 9).unwrap()), vec!["f1", "f2"]);
    assert_eq!(ids(project.indexed_word_matches("pars", true, 9).unwrap()), vec!["f1"]);
    assert!(ids(project.indexed_word_matches("loads", true, 9).unwrap()).is_empty());
}

#[test]
fn rit_an_id_alone_is_not_evidence_of_a_word() {
    let id_only = Node {
        qualified_name: "pkg::alpha".into(),
        ..with_text("zqxid", "alpha", "", NodeKind::Function)
    };
    let dir = TestProject::with_rows("probe-id-only", &[id_only], &[], &[], true);
    let project = dir.open();
    assert!(ids(project.indexed_word_matches("zqxid", false, 5).unwrap()).is_empty());
    assert!(ids(project.indexed_word_matches("zqxid", true, 5).unwrap()).is_empty());
}

#[test]
fn rit_qualified_name_signature_and_docstring_words_are_general_evidence_never_name_evidence() {
    let qualified = Node {
        qualified_name: "pkg::zqxqual".into(),
        ..with_text("q1", "alpha", "", NodeKind::Function)
    };
    let signed = Node {
        signature: Some("fn zqxsig(x: u8)".into()),
        ..with_text("s1", "beta", "", NodeKind::Function)
    };
    let documented = with_text("d1", "gamma", "zqxdoc words", NodeKind::Function);
    let dir = TestProject::with_rows(
        "probe-general-columns",
        &[qualified, signed, documented],
        &[],
        &[],
        true,
    );
    let project = dir.open();
    assert_eq!(ids(project.indexed_word_matches("zqxqual", false, 5).unwrap()), vec!["q1"]);
    assert_eq!(ids(project.indexed_word_matches("zqxsig", false, 5).unwrap()), vec!["s1"]);
    assert_eq!(ids(project.indexed_word_matches("zqxdoc", false, 5).unwrap()), vec!["d1"]);
    for word in ["zqxqual", "zqxsig", "zqxdoc"] {
        assert!(ids(project.indexed_word_matches(word, true, 5).unwrap()).is_empty(), "{word}");
    }
}

#[test]
fn rit_file_and_import_names_are_not_name_evidence() {
    let dir = TestProject::with_rows(
        "probe-file-kind",
        &[with_text("f1", "parse_config.rs", "", NodeKind::File)],
        &[],
        &[],
        true,
    );
    let project = dir.open();
    assert!(ids(project.indexed_word_matches("parse", true, 5).unwrap()).is_empty());
    assert_eq!(ids(project.indexed_word_matches("parse", false, 5).unwrap()), vec!["f1"]);
}

#[test]
fn rit_the_limit_caps_the_hits() {
    let dir = TestProject::with_rows(
        "probe-limit",
        &[
            with_text("f1", "parse_a", "", NodeKind::Function),
            with_text("f2", "parse_b", "", NodeKind::Function),
            with_text("f3", "parse_c", "", NodeKind::Function),
        ],
        &[],
        &[],
        true,
    );
    assert_eq!(ids(dir.open().indexed_word_matches("parse", true, 2).unwrap()).len(), 2);
}

#[test]
fn rit_a_sidecar_the_store_moved_past_since_open_is_not_read() {
    let dir = TestProject::with_rows(
        "probe-deleted",
        &[with_text("f1", "parse_config", "", NodeKind::Function)],
        &[],
        &[file_record("src/a.rs", Language::Rust, 1)],
        true,
    );
    let project = dir.open();
    let writer = Store::open_writer(&database_path(dir.root())).unwrap();
    assert_eq!(writer.delete_file_rows("src/a.rs").unwrap(), 1);
    writer.close().unwrap();
    assert!(project.indexed_word_matches("parse", false, 5).unwrap().is_none());
}
