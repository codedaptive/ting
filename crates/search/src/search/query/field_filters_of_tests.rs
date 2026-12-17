// codechi:test zit
//! `field_filters_of`.

use crate::search::query::field_filters_of;
use crate::search::query::parse_query;

#[test]
fn is_none_without_path_or_name_filters() {
    assert!(field_filters_of(&parse_query("kind:function auth")).is_none());
}

#[test]
fn lowercases_values_with_unicode_folding() {
    let f = field_filters_of(&parse_query("path:Src/ÄPI name:Handler")).unwrap();
    assert_eq!(f.paths, vec!["src/äpi"]);
    assert_eq!(f.names, vec!["handler"]);
    let f = field_filters_of(&parse_query("name:Foo")).unwrap();
    assert!(f.paths.is_empty());
}
