// codechi:test rit
use super::node_fts_columns;
use super::rank_fixture::node;
use ::shared::Node;
use ::fts_tokens::FtsToken;

fn texts(columns: &[Vec<FtsToken>]) -> Vec<Vec<&str>> {
    columns
        .iter()
        .map(|column| column.iter().map(|t| t.text.as_str()).collect())
        .collect()
}

#[test]
fn columns_are_id_name_qualified_name_docstring_signature_in_that_order() {
    let n = Node {
        docstring: Some("Loads the file.".into()),
        signature: Some("fn parse_config(path)".into()),
        ..node("node-42", "parseConfig", "src/config.rs")
    };
    assert_eq!(
        texts(&node_fts_columns(&n)),
        vec![
            vec!["node", "42"],
            vec!["parseconfig"],
            vec!["src", "config", "rs", "parseconfig"],
            vec!["loads", "the", "file"],
            vec!["fn", "parse", "config", "path"],
        ]
    );
}

#[test]
fn a_missing_docstring_or_signature_is_an_empty_column_not_a_dropped_one() {
    let columns = node_fts_columns(&node("a", "Alpha", "f.rs"));
    assert_eq!(columns.len(), 5);
    assert!(columns[3].is_empty());
    assert!(columns[4].is_empty());
}

#[test]
fn name_and_path_columns_fold_case_and_diacritics_as_unicode61_does() {
    let columns = node_fts_columns(&node("n1", "Été", "f.rs"));
    assert_eq!(texts(&columns)[1], vec!["ete"]);
    assert_eq!(texts(&columns)[2], vec!["f", "rs", "ete"]);
}
