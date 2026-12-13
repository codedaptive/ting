use cli_host_server::{parse_serve_args, ServeOptions};

fn args(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| s.to_string()).collect()
}

#[test]
fn serve_preserves_every_option_value_and_the_order_of_focus_paths() {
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
    assert_eq!(
        parse_serve_args(&args(&["--focus", "--mcp"]))
            .unwrap()
            .focus,
        args(&["--mcp"])
    );
}

#[test]
fn invalid_serve_arguments_name_the_option_or_operand() {
    assert_eq!(
        parse_serve_args(&args(&["--mcp", "--watch-me"])),
        Err("error: unknown option '--watch-me'".into())
    );
    assert_eq!(
        parse_serve_args(&args(&["-x"])),
        Err("error: unknown option '-x'".into())
    );
    assert_eq!(
        parse_serve_args(&args(&["--mcp", "extra"])),
        Err("error: too many arguments for 'serve'. Expected 0 arguments but got 1.".into())
    );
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
