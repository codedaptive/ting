// codechi:test zut
use super::swift_std_supers::swift_std_supers;

#[test]
fn collection_types_refine_their_protocols() {
    assert_eq!(swift_std_supers("Collection"), Some(&["Sequence"][..]));
    assert_eq!(swift_std_supers("String").map(|s| s.len()), Some(2));
    assert_eq!(swift_std_supers("UIView"), None);
}
