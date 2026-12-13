use std::fs;
use std::path::Path;

use crate::cleanup::{run_sh, ShRun};
use crate::test_dir::TestDir;

pub fn fork_fixture() -> TestDir {
    let dir = TestDir::new("fork-mcp");
    for name in ["repo", "state", "home"] {
        fs::create_dir_all(dir.path.join(name)).unwrap();
    }
    dir.write("fork/dist/bin/codegraph.js", include_str!("fake_fork.js"));
    dir
}

pub fn query(root: &Path, tool: &str, tokens: &[String], error: bool) -> ShRun {
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/parity/tool/tool.sh");
    let repo = root.join("repo").display().to_string();
    let mut args = vec!["fork", "mcp-query", &repo, tool];
    args.extend(tokens.iter().map(String::as_str));
    let mut env = vec![
        ("PATH".into(), std::env::var("PATH").unwrap()),
        ("PARITY_FORK".into(), root.join("fork").display().to_string()),
        ("PARITY_STATE".into(), root.join("state").display().to_string()),
        ("PARITY_HOME".into(), root.join("home").display().to_string()),
        ("FAKE_LOG".into(), root.join("fork.log").display().to_string()),
    ];
    if error { env.push(("FAKE_ERROR".into(), "1".into())); }
    run_sh(&script, &args, &env)
}

pub fn rows() -> Vec<Vec<String>> {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/parity/queries.tsv"))
        .unwrap().lines().filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(|line| line.split('\t').map(str::to_string).collect()).collect()
}
