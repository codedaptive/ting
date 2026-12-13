use super::*;

pub(super) fn starts_and_answers(args: &[&str], expected: &[&str]) {
    let _slot = process_slot(false);
    let project = fixture();
    let server = Server::outside_root();
    assert_server_running(&server, project.root(), false);
    let start = started(&server, project.root(), project.root(), args);
    assert_eq!(start.status.code(), Some(0), "{}", String::from_utf8_lossy(&start.stderr));
    assert_server_running(&server, project.root(), true);
    let output = server.command(project.root()).args(args).output().unwrap();
    assert_eq!(output.status.code(), Some(0), "{}", String::from_utf8_lossy(&output.stderr));
    let text = String::from_utf8(output.stdout).unwrap();
    match args[0] {
        "explore" => assert_eq!(masked(&text), masked(&explore_answer(&project, None))),
        "suspects" => assert_eq!(masked(&text), "No suspect call edges.\n\nIndex: [state]\n"),
        _ => for part in expected {
            assert!(text.contains(part), "missing {part:?} in {text:?}");
        },
    }
}

fn explore_fixture() -> TestProject {
    let nodes = [
        symbol("alpha", NodeKind::Function, "alpha", "inside/a.rs", 1),
        symbol("beta", NodeKind::Function, "beta", "inside/b.rs", 1),
    ];
    let edges = [Edge {
        source: "alpha".into(), target: "beta".into(), kind: EdgeKind::Calls,
        metadata: None, line: Some(1), column: None, provenance: None,
    }];
    let sources = [("inside/a.rs", "pub fn alpha() { beta(); }\n"), ("inside/b.rs", "pub fn beta() {}\n")];
    let files = sources.map(|(path, source)| indexed_file(path, Language::Rust, source));
    let project = TestProject::with_rows("routed-explore-cases", &nodes, &edges, &files, true);
    write_sources(&project, &sources);
    settle_index(project.root());
    project
}

pub(super) fn explore_case(case: &str) {
    let _slot = process_slot(false);
    let project = explore_fixture();
    let server = Server::outside_root();
    started(&server, project.root(), project.root(), &["suspects", "-p", project.root().to_str().unwrap()]);
    let outside = std::env::temp_dir();
    let mut command = server.command(if case == "outside" { outside.as_path() } else { project.root() });
    command.arg("explore");
    if case == "empty" {
        command.arg("");
    } else {
        command.arg("alpha");
    }
    if case == "outside" {
        command.arg("-p").arg(project.root());
    }
    if case == "cap" {
        let full = server.command(project.root()).args(["explore", "alpha"]).output().unwrap();
        assert_eq!(full.status.code(), Some(0), "{:?}", full);
        let full = String::from_utf8(full.stdout).unwrap();
        assert_eq!(masked(&full), masked(&explore_answer(&project, None)));
        assert_eq!(full.lines().filter(|line| line.starts_with("**`") && line.contains("`** —")).count(), 2, "{full}");
        command.args(["--max-files", "1"]);
    }
    let output = command.output().unwrap();
    let text = String::from_utf8(output.stdout).unwrap();
    if case == "empty" {
        assert_eq!(output.status.code(), Some(1));
        assert_eq!(text, "Error: query must be a non-empty string\n");
    } else {
        assert_eq!(output.status.code(), Some(0), "{}", String::from_utf8_lossy(&output.stderr));
        assert_eq!(masked(&text), masked(&explore_answer(&project, if case == "cap" { Some(1) } else { None })));
        if case == "cap" {
            assert_eq!(text.lines().filter(|line| line.starts_with("**`") && line.contains("`** —")).count(), 1, "{text}");
        }
    }
}
