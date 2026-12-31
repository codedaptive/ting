// codechi:test zit
use super::parse_xiu_cli_args::parse_xiu_cli_args;
use super::xiu_cli_args::XiuCliArgs;
use super::xiu_form::XiuForm;
use serde_json::Map;

const SINGLE: XiuForm = XiuForm {
    command: "symbol",
    tool: "symbol",
    operands: &["symbol"],
    variadic: false,
    tool_args: |_| Map::new(),
    render: |_| String::new(),
};
const VARIADIC: XiuForm = XiuForm {
    command: "changed",
    tool: "changed",
    operands: &["paths"],
    variadic: true,
    tool_args: |_| Map::new(),
    render: |_| String::new(),
};
const TWO: XiuForm = XiuForm {
    command: "module-path",
    tool: "module_path",
    operands: &["file", "language"],
    variadic: false,
    tool_args: |_| Map::new(),
    render: |_| String::new(),
};

fn parsed(operands: &[&str], path: Option<&str>, json: bool, help: bool) -> Result<XiuCliArgs, String> {
    let operands = operands.iter().map(|s| s.to_string()).collect();
    Ok(XiuCliArgs { operands, path: path.map(Into::into), json, help })
}

#[test]
fn zut_parse_xiu_cli_args() {
    let rows: [(&XiuForm, &[&str], Result<XiuCliArgs, String>); 22] = [
        (&SINGLE, &["alpha"], parsed(&["alpha"], None, false, false)),
        (&SINGLE, &["alpha", "-p", "repo", "--json"], parsed(&["alpha"], Some("repo"), true, false)),
        (&SINGLE, &["--path", "repo", "alpha"], parsed(&["alpha"], Some("repo"), false, false)),
        (&SINGLE, &["--path=repo", "alpha"], parsed(&["alpha"], Some("repo"), false, false)),
        (&SINGLE, &["-p", "old", "alpha", "--path", "new"], parsed(&["alpha"], Some("new"), false, false)),
        (&SINGLE, &["--", "--json"], parsed(&["--json"], None, false, false)),
        (&VARIADIC, &["b.ts", "a.ts", "--json", "--", "-p", "c.ts"], parsed(&["b.ts", "a.ts", "-p", "c.ts"], None, true, false)),
        (&VARIADIC, &["one.ts"], parsed(&["one.ts"], None, false, false)),
        (&SINGLE, &[], Err("error: missing required argument 'symbol'".into())),
        (&VARIADIC, &["--json"], Err("error: missing required argument 'paths'".into())),
        (&SINGLE, &["a", "b"], Err("error: too many arguments for 'symbol'. Expected 1 argument but got 2.".into())),
        (&SINGLE, &["a", "--bogus"], Err("error: unknown option '--bogus'".into())),
        (&SINGLE, &["a", "-p"], Err("error: option '-p, --path <path>' argument missing".into())),
        (&TWO, &["src/a.rs", "rust"], parsed(&["src/a.rs", "rust"], None, false, false)),
        (&TWO, &["src/a.rs"], Err("error: missing required argument 'language'".into())),
        (&TWO, &[], Err("error: missing required argument 'file'".into())),
        (
            &TWO,
            &["a", "b", "c"],
            Err("error: too many arguments for 'module-path'. Expected 2 arguments but got 3.".into()),
        ),
        (&SINGLE, &["--help"], parsed(&[], None, false, true)),
        (&SINGLE, &["-h"], parsed(&[], None, false, true)),
        (&TWO, &["a", "b", "c", "--help"], parsed(&["a", "b", "c"], None, false, true)),
        (&SINGLE, &["a", "--bogus", "--help"], parsed(&["a"], None, false, true)),
        (&VARIADIC, &["-h"], parsed(&[], None, false, true)),
    ];
    for (form, args, want) in rows {
        let argv: Vec<String> = args.iter().map(|s| s.to_string()).collect();
        assert_eq!(parse_xiu_cli_args(form, &argv), want, "{} {args:?}", form.command);
    }
}
