// codechi:test zut
use super::FreshSyncError;

#[test]
fn clone_preserves_each_variant() {
    for error in [
        FreshSyncError::LockContended("locked".into()),
        FreshSyncError::Failed("failed".into()),
        FreshSyncError::NoBuilder,
    ] {
        assert_eq!(error.clone(), error);
    }
}

#[test]
fn different_variants_are_not_equal_even_with_the_same_message() {
    assert_ne!(FreshSyncError::LockContended("m".into()), FreshSyncError::Failed("m".into()));
}

#[test]
fn different_messages_are_not_equal() {
    assert_ne!(FreshSyncError::Failed("a".into()), FreshSyncError::Failed("b".into()));
}

#[test]
fn debug_names_variants_and_preserves_messages() {
    assert_eq!(format!("{:?}", FreshSyncError::LockContended("m".into())), "LockContended(\"m\")");
    assert_eq!(format!("{:?}", FreshSyncError::Failed("a".into())), "Failed(\"a\")");
    assert_eq!(format!("{:?}", FreshSyncError::NoBuilder), "NoBuilder");
}
