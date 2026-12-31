// codechi:test zit
use super::harness::Harness;

#[test]
fn zut_known_ids_parse_and_others_do_not() {
    assert_eq!(Harness::from_id("claude"), Some(Harness::Claude));
    assert_eq!(Harness::from_id("codex"), Some(Harness::Codex));
    assert_eq!(Harness::from_id("grok"), Some(Harness::Grok));
    assert_eq!(Harness::from_id("cursor"), None);
    assert_eq!(Harness::from_id("Claude"), None);
    assert_eq!(Harness::from_id(""), None);
}
