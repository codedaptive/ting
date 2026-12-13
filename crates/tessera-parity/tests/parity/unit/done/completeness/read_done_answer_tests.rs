use crate::done::completeness::{read_done_answer, DoneAnswer};

fn done(id: &str, tool: &str, cli: bool, quiet: bool, stdout: &[&str], stderr: &[&str]) -> DoneAnswer {
    let lines = |lines: &[&str]| lines.iter().map(|line| line.to_string()).collect();
    DoneAnswer { id: id.into(), tool: tool.into(), cli, quiet, stdout: lines(stdout), stderr: lines(stderr) }
}

fn zut_read_done_answer() {
    let plain = "Complete.\nIndex: abc write 1\n--- exit 0 ---\n";
    let split = "a.swift\n--- stderr ---\nComplete.\n--- exit 0 ---\n";
    let lines = ["Complete.", "Index: abc write 1"];
    for (case, row, text, expected) in [
        ("a cli row, stdout alone", "cli\tcallers/q.cli-text\tcallers\tq", plain, Ok(done("callers/q.cli-text", "callers", true, false, &lines, &[]))),
        ("a call row is the MCP tool", "call\tcallers/q.mcp-text\tcallers\t{}", plain, Ok(done("callers/q.mcp-text", "callers", false, false, &lines, &[]))),
        ("a query row of callers -j goes to the CLI", "query\tcallers/q\tcallers\tq\t-j", plain, Ok(done("callers/q", "callers", true, false, &lines, &[]))),
        ("a query row of impact without -j goes to MCP", "query\timpact/q\timpact\tq", plain, Ok(done("impact/q", "impact", false, false, &lines, &[]))),
        ("a query row of orphans --json goes to MCP", "query\torphans/q\torphans\t-b\tx\t--json", plain, Ok(done("orphans/q", "orphans", false, false, &lines, &[]))),
        ("a query row of affected goes to the CLI", "query\taffected/q\taffected\tf", plain, Ok(done("affected/q", "affected", true, false, &lines, &[]))),
        ("-q is quiet; stderr split off, exit dropped", "cli\taffected/q\taffected\tf\t-q", split, Ok(done("affected/q", "affected", true, true, &["a.swift"], &["Complete."]))),
        ("--quiet is quiet", "cli\taffected/q\taffected\tf\t--quiet", split, Ok(done("affected/q", "affected", true, true, &["a.swift"], &["Complete."]))),
        ("no answer id", "cli", plain, Err("forms.tsv row has no answer id: cli".to_string())),
        ("an id without a tool", "cli\tq\tcallers", plain, Err("answer id is not <tool>/<id>: q".to_string())),
        ("an unknown route", "ask\tcallers/q\tcallers", plain, Err("callers/q: unknown route ask".to_string())),
    ] {
        assert_eq!(read_done_answer(row, text), expected, "{case}");
    }
}

case_table! {
    zut_read_done_answer,
}
