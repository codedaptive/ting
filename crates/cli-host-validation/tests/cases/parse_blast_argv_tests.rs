use cli_host_validation::{BlastCliArgs, parse_blast_argv};

fn parse(args: &[&str]) -> BlastCliArgs {
    parse_blast_argv(&args.iter().map(|s| s.to_string()).collect::<Vec<_>>())
}

#[test]
fn value_options_accept_short_long_and_equals_forms_and_keep_the_last_value() {
    let args = parse(&["--base", "main", "--depth", "all", "--format", "json"]);
    assert_eq!(args.base.as_deref(), Some("main"));
    assert_eq!(args.depth.as_deref(), Some("all"));
    assert_eq!(args.format.as_deref(), Some("json"));
    let args = parse(&["-b", "origin/main", "-d", "3", "-f", "markdown"]);
    assert_eq!(args.base.as_deref(), Some("origin/main"));
    assert_eq!(args.depth.as_deref(), Some("3"));
    assert_eq!(args.format.as_deref(), Some("markdown"));
    let args = parse(&["--base=origin/main", "--depth=3", "--format=markdown"]);
    assert_eq!(args.base.as_deref(), Some("origin/main"));
    assert_eq!(args.depth.as_deref(), Some("3"));
    assert_eq!(args.format.as_deref(), Some("markdown"));
    assert_eq!(parse(&["--base=a=b"]).base.as_deref(), Some("a=b"));
    for args in [&["--path", "repo"][..], &["-p", "repo"], &["--path=repo"], &["-p=repo"]] {
        assert_eq!(parse(args).path.as_deref(), Some("repo"));
    }
    assert_eq!(parse(&["--base", "one", "-b", "two"]).base.as_deref(), Some("two"));
}

#[test]
fn a_value_must_be_nonempty_and_cannot_be_another_known_flag() {
    assert_eq!(parse(&["--base"]).error.as_deref(), Some("✗ --base needs a value"));
    assert_eq!(parse(&["-d", "3", "--format"]).error.as_deref(), Some("✗ --format needs a value"));
    let args = parse(&["--base", "--depth", "3"]);
    assert_eq!(args.error.as_deref(), Some("✗ --base needs a value"));
    assert_eq!(args.base, None);
    assert_eq!(parse(&["-b", "--format=json"]).error.as_deref(), Some("✗ -b needs a value"));
    assert_eq!(parse(&["--base", "--strict"]).error.as_deref(), Some("✗ --base needs a value"));
    assert_eq!(parse(&["--depth="]).error.as_deref(), Some("✗ --depth needs a value"));
    let args = parse(&["--depth", "-1"]);
    assert_eq!(args.error, None);
    assert_eq!(args.depth.as_deref(), Some("-1"));
    assert_eq!(parse(&["--path"]).error.as_deref(), Some("✗ --path needs a value"));
    assert_eq!(parse(&["-p", "--strict"]).error.as_deref(), Some("✗ -p needs a value"));
}

#[test]
fn zut_ignores_object_prototype_tokens() {
    let args = parse(&["toString", "constructor", "--base", "constructor"]);
    assert_eq!(args, BlastCliArgs { base: Some("constructor".into()), ..Default::default() });
}

#[test]
fn zut_strict_switch_rejects_a_value() {
    assert!(parse(&["--strict"]).strict);
    assert_eq!(parse(&["--strict=yes"]).error.as_deref(), Some("✗ --strict takes no value"));
}
