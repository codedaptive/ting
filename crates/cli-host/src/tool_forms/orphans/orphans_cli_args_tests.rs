// codechi:test zut
use super::orphans_cli_args::OrphansCliArgs;

#[test]
fn zut_default_is_every_option_absent() {
    let args = OrphansCliArgs::default();
    assert_eq!(args.base, None);
    assert_eq!(args.json, false);
    assert_eq!(args.path, None);
}

#[test]
fn zut_equality_compares_every_field() {
    let args = OrphansCliArgs { base: None, json: false, path: None };
    assert_ne!(args, OrphansCliArgs { base: Some("main".into()), json: false, path: None });
    assert_ne!(args, OrphansCliArgs { base: None, json: true, path: None });
    assert_ne!(args, OrphansCliArgs { base: None, json: false, path: Some("repo".into()) });
}

#[test]
fn zut_clone_is_equal() {
    let args = OrphansCliArgs {
        base: Some(" main ".into()),
        json: true,
        path: Some("../x".into()),
    };
    assert_eq!(args.clone(), OrphansCliArgs {
        base: Some(" main ".into()),
        json: true,
        path: Some("../x".into()),
    });
}
