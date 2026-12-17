// codechi:test zut
use crate::orphans::mention_batches;

#[test]
fn batches_charge_utf8_and_escaped_dollar_bytes() {
    let unicode = vec!["a".to_string(), "ü".to_string(), "b".to_string()];
    assert_eq!(mention_batches(&unicode, 52), vec![vec!["a", "ü"], vec!["b"]]);
    let dollar = vec!["a".to_string(), "b$c".to_string()];
    assert_eq!(mention_batches(&dollar, 52), vec![vec!["a"], vec!["b$c"]]);
}

#[test]
fn oversized_name_stands_alone_without_losing_neighboring_names() {
    let names = vec!["a".to_string(), "0123456789".to_string(), "b".to_string()];
    assert_eq!(mention_batches(&names, 49), vec![vec!["a"], vec!["0123456789"], vec!["b"]]);
    assert!(mention_batches(&[], 49).is_empty());
}
