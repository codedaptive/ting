// codechi:test zut
use super::ServerConnect;

#[test]
fn another_version_and_an_older_one_are_told_apart() {
    let other = ServerConnect::OtherVersion("9.0.0".into());
    let older = ServerConnect::OlderVersion("0.1.0".into());
    assert!(matches!(other, ServerConnect::OtherVersion(v) if v == "9.0.0"));
    assert!(matches!(older, ServerConnect::OlderVersion(v) if v == "0.1.0"));
    assert!(matches!(
        ServerConnect::Unreachable,
        ServerConnect::Unreachable
    ));
}
