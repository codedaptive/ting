use crate::done::served::{read_commands, CommandClass, CommandRow};

fn row(id: &str, word: &str, class: CommandClass, args: &[&str], stdin: Option<&str>, expect: Option<&str>,
    site: &str, reason: Option<&str>) -> CommandRow {
    CommandRow {
        id: id.into(),
        word: word.into(),
        class,
        args: args.iter().map(|arg| arg.to_string()).collect(),
        stdin: stdin.map(Into::into),
        expect: expect.map(Into::into),
        site: site.into(),
        reason: reason.map(Into::into),
    }
}

fn zut_read_commands() {
    let err = |text: &str| Err::<Vec<CommandRow>, String>(text.to_string());
    for (case, text, want) in [
        ("rows, comments and blanks skipped",
            "# h\n\nquery\tquery\tsame\talpha\t-\tsrc/a.rs:1\tcrates/cli/src/run.rs:103\t-\n  \n\
             opt-cap-v\t-V\texit\t--base HEAD~1\tstdin/x.txt\t-\ta.rs:7\tit varies\n\
             init\tinit\tfresh\t-\t-\t-\ta.rs:9\tit writes\nhook\tprompt-hook\tnot-run\t-\t-\t-\ta.rs:1\tno\n",
            Ok(vec![
                row("query", "query", CommandClass::Same, &["alpha"], None, Some("src/a.rs:1"), "crates/cli/src/run.rs:103", None),
                row("opt-cap-v", "-V", CommandClass::Exit, &["--base", "HEAD~1"], Some("stdin/x.txt"), None, "a.rs:7", Some("it varies")),
                row("init", "init", CommandClass::Fresh, &[], None, None, "a.rs:9", Some("it writes")),
                row("hook", "prompt-hook", CommandClass::NotRun, &[], None, None, "a.rs:1", Some("no")),
            ])),
        ("empty text", "", Ok(vec![])),
        ("seven cells", "# h\na\ta\tsame\t-\t-\t-\ta.rs:1\n", err("line 2: 7 tab-separated cells, want 8: a\ta\tsame\t-\t-\t-\ta.rs:1")),
        ("unknown class", "a\ta\tsometimes\t-\t-\t-\ta.rs:1\t-", err("line 1: unknown class `sometimes`, want same, exit, fresh or not-run")),
        ("upper-case id", "Opt-V\t-V\tsame\t-\t-\t-\ta.rs:1\t-", err("line 1: id `Opt-V` is not [a-z0-9-]+ starting with a letter or digit")),
        ("id starting with -", "-v\t-v\tsame\t-\t-\t-\ta.rs:1\t-", err("line 1: id `-v` is not [a-z0-9-]+ starting with a letter or digit")),
        ("duplicate id", "a\ta\tsame\t-\t-\t-\ta.rs:1\t-\na\tb\tsame\t-\t-\t-\ta.rs:2\t-", err("line 2: duplicate id `a`")),
        ("site without a line", "a\ta\tsame\t-\t-\t-\ta.rs\t-", err("line 1: site `a.rs` is not <path>:<positive line>")),
        ("site at line 0", "a\ta\tsame\t-\t-\t-\ta.rs:0\t-", err("line 1: site `a.rs:0` is not <path>:<positive line>")),
        ("site line not a number", "a\ta\tsame\t-\t-\t-\ta.rs:+3\t-", err("line 1: site `a.rs:+3` is not <path>:<positive line>")),
        ("site without a path", "a\ta\tsame\t-\t-\t-\t:3\t-", err("line 1: site `:3` is not <path>:<positive line>")),
        ("exit without a reason", "a\ta\texit\t-\t-\t-\ta.rs:1\t-", err("line 1: class `exit` needs a reason")),
        ("fresh without a reason", "a\ta\tfresh\t-\t-\t-\ta.rs:1\t-", err("line 1: class `fresh` needs a reason")),
        ("not-run without a reason", "a\ta\tnot-run\t-\t-\t-\ta.rs:1\t-", err("line 1: class `not-run` needs a reason")),
    ] {
        assert_eq!(read_commands(text), want, "{case}");
    }
}

case_table! {
    zut_read_commands,
}
