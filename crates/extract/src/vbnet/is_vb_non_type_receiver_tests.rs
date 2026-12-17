// codechi:test zut
use super::is_vb_non_type_receiver;

#[test]
fn zut_namespace_roots_and_builtin_types_in_any_case() {
    for receiver in ["System.IO.Path", "My.Settings", "global.X", "String", "INTEGER", "UShort.MaxValue", "Microsoft"] {
        assert!(is_vb_non_type_receiver(receiver), "{receiver}");
    }
}

#[test]
fn zut_project_receivers_are_sent() {
    for receiver in ["AppSession", "Me._h", "x", "{Holder}", "Systems.Foo", "MyApp.Settings"] {
        assert!(!is_vb_non_type_receiver(receiver), "{receiver}");
    }
}
