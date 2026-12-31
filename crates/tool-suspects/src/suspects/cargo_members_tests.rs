// codechi:test zut
use super::*;

#[test]
fn normalizes_deduplicates_and_stably_orders_members() {
    let map = vec![
        ("root-pkg".into(), ".".into()),
        ("first".into(), "./aa".into()),
        ("other".into(), "bb".into()),
        ("long-name".into(), "././aa/deep".into()),
        ("new-alias".into(), "aa".into()),
    ];
    let members = cargo_members(&map);
    let pairs: Vec<_> = members.iter().map(|m| (m.dir.as_str(), m.name.as_str())).collect();
    assert_eq!(pairs, vec![("aa/deep", "long_name"), ("aa", "new_alias"), ("bb", "other"), ("", "root_pkg")]);
}
