// codechi:test zut
use super::FocusArgError;

#[test]
fn displays_the_message_alone() {
    assert_eq!(
        FocusArgError("--focus .. leaves the repository root".into()).to_string(),
        "--focus .. leaves the repository root"
    );
}
