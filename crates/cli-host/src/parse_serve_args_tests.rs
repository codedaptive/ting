// codechi:test rit
use super::{parse_serve_args, ServeOptions};

fn args(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| s.to_string()).collect()
}

#[test]
fn no_arguments_is_the_default() {
    assert_eq!(parse_serve_args(&[]), Ok(ServeOptions::default()));
}

#[test]
fn reads_every_option_in_both_spellings_and_keeps_focus_order() {
    let got = parse_serve_args(&args(&[
        "--mcp",
        "--focus",
        "src",
        "--focus=lib/",
        "-p",
        "/r",
        "--no-watch",
        "--focus",
        "src",
    ]));
    assert_eq!(
        got,
        Ok(ServeOptions {
            path: Some("/r".into()),
            mcp: true,
            focus: args(&["src", "lib/", "src"]),
            no_watch: true
        })
    );
    assert_eq!(
        parse_serve_args(&args(&["--path", "a"]))
            .unwrap()
            .path
            .as_deref(),
        Some("a")
    );
    assert_eq!(
        parse_serve_args(&args(&["--path=b"]))
            .unwrap()
            .path
            .as_deref(),
        Some("b")
    );
    assert_eq!(
        parse_serve_args(&args(&["-p", "x", "--path", "y"]))
            .unwrap()
            .path
            .as_deref(),
        Some("y")
    );
}

#[test]
fn an_unknown_option_is_refused_naming_it() {
    assert_eq!(
        parse_serve_args(&args(&["--mcp", "--watch-me"])),
        Err("error: unknown option '--watch-me'".into())
    );
    assert_eq!(
        parse_serve_args(&args(&["-x"])),
        Err("error: unknown option '-x'".into())
    );
}

#[test]
fn a_positional_argument_is_refused() {
    assert_eq!(
        parse_serve_args(&args(&["--mcp", "extra"])),
        Err("error: too many arguments for 'serve'. Expected 0 arguments but got 1.".into())
    );
}

#[test]
fn an_option_without_its_value_is_refused() {
    assert_eq!(
        parse_serve_args(&args(&["--focus"])),
        Err("error: option '--focus <dir>' argument missing".into())
    );
    assert_eq!(
        parse_serve_args(&args(&["--mcp", "-p"])),
        Err("error: option '-p, --path <path>' argument missing".into())
    );
    assert_eq!(
        parse_serve_args(&args(&["--path"])),
        Err("error: option '-p, --path <path>' argument missing".into())
    );
}

#[test]
fn a_value_that_looks_like_an_option_is_still_the_value() {
    assert_eq!(
        parse_serve_args(&args(&["--focus", "--mcp"]))
            .unwrap()
            .focus,
        args(&["--mcp"])
    );
}
