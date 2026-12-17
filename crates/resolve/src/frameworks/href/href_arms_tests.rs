// codechi:test zit
use super::{href_arms, HrefLiteral};

fn literal(path: &str, alternates: Vec<HrefLiteral>) -> HrefLiteral {
    HrefLiteral { path: path.into(), display: path.into(), alternates }
}

// Fork frameworks/expo-router.ts:298-300.
#[test]
fn zut_plain_href_is_its_only_arm() {
    let href = literal("/a", vec![]);
    assert_eq!(href_arms(&href).iter().map(|a| a.path.as_str()).collect::<Vec<_>>(), ["/a"]);
}

// Fork frameworks/expo-router.ts:298-300.
#[test]
fn zut_alternates_follow_the_href_in_order() {
    let href = literal("/a", vec![literal("/b", vec![]), literal("/c", vec![])]);
    assert_eq!(href_arms(&href).iter().map(|a| a.path.as_str()).collect::<Vec<_>>(), ["/a", "/b", "/c"]);
}
