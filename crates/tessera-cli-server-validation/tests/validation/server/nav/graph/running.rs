use super::*;

/// `<command> -p <repo> <args...> -- <symbol>`, as the fork's tests run it.
pub(super) fn run(p: &Project, command: &str, symbol: &str, args: &[&str]) -> Outcome {
    let repo = p.repo_text();
    let mut argv = vec![command, "-p", repo.as_str()];
    argv.extend_from_slice(args);
    argv.extend(["--", symbol]);
    p.run(&argv)
}

/// `run` with `--json`: exit 0, nothing on stderr, and the fork's part (`fork_json`).
/// Callees keeps its raw text for JavaScript number spellings; other commands return pretty JSON.
pub(super) fn json_text(p: &Project, command: &str, symbol: &str, args: &[&str]) -> (Value, String) {
    let mut args = args.to_vec();
    args.push("--json");
    let r = run(p, command, symbol, &args);
    assert_eq!((r.code, r.err.as_str()), (0, ""), "{command} {symbol} {args:?}: {r:?}");
    let value: Value = serde_json::from_str(&r.out).unwrap_or_else(|e| panic!("{e}: {}", r.out));
    let fork = fork_json(command, value.clone());
    let raw = if command == "callees" {
        r.out
    } else {
        assert_eq!(r.out, pretty(&value), "{command} {symbol} {args:?}: pretty JSON");
        pretty(&fork)
    };
    (fork, raw)
}

pub(super) fn json(p: &Project, command: &str, symbol: &str, args: &[&str]) -> Value {
    json_text(p, command, symbol, args).0
}

/// `run`: exit 0, nothing on stderr, and the text before the end block (`fork_text`).
pub(super) fn text(p: &Project, command: &str, symbol: &str, args: &[&str]) -> String {
    let r = run(p, command, symbol, args);
    assert_eq!((r.code, r.err.as_str()), (0, ""), "{command} {symbol} {args:?}: {r:?}");
    fork_text(command, &r.out)
}

/// `run`, whose stdout must be the fork's text answer `fork` followed by the end block (`with_end`).
pub(super) fn assert_text(p: &Project, command: &str, symbol: &str, args: &[&str], fork: &str) {
    let r = run(p, command, symbol, args);
    assert_eq!(r, answered(command, fork, &r), "{command} {symbol} {args:?}");
}
