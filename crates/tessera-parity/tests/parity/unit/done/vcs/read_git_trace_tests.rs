use crate::done::vcs::{read_git_trace, GitCall};

fn call(chain: &[&str], args: &[&str]) -> GitCall {
    GitCall { chain: chain.iter().map(|s| s.to_string()).collect(), args: args.iter().map(|s| s.to_string()).collect() }
}

fn zut_read_git_trace() {
    for (case, text, want) in [
        ("chain and args, blank lines skipped",
            "ccting,ccting,zsh\trev-parse\x1f--show-toplevel\n\n  \nsh,login\t-c\x1fuser.name=parity\x1fcommit\x1f-m\x1fa b\n",
            vec![
                call(&["ccting", "ccting", "zsh"], &["rev-parse", "--show-toplevel"]),
                call(&["sh", "login"], &["-c", "user.name=parity", "commit", "-m", "a b"]),
            ]),
        ("no args", "ccting\t\n", vec![call(&["ccting"], &[])]),
        ("an empty chain", "\tstatus\n", vec![call(&[], &["status"])]),
        ("no tab", "ccting,launchd", vec![call(&["ccting", "launchd"], &[])]),
        ("empty text", "", vec![]),
    ] {
        assert_eq!(read_git_trace(text), want, "{case}");
    }
}

case_table! {
    zut_read_git_trace,
}
