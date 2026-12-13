use super::*;

pub(super) fn guidance_note_case(case: &str) {
    let _slot = process_slot(false);
    let repo = Repo::new(case);
    let fixture = fixture();
    let suspects_answer = if case == "suspects" {
        let projects = ::tool_support::registry::index_root_fixture_tests::open_table();
        let args = serde_json::json!({"limit": 50, "maxEdgesPerTarget": 5, "format": "text"});
        let call = ::tool_support::registry::index_root_fixture_tests::wire_call(fixture.root(), fixture.root(), args, &projects);
        let registry = ::cli::registry::tool_registry();
        let tool = registry.get("suspects").unwrap();
        Some(tool.call(&call).unwrap())
    } else {
        None
    };
    let sub = repo.repo().join("sub");
    std::fs::create_dir_all(sub.join("inside")).unwrap();
    std::fs::rename(fixture.root().join(DEFAULT_INDEX_DIR), sub.join(DEFAULT_INDEX_DIR)).unwrap();
    std::fs::write(sub.join("inside/a.rs"), "pub fn alpha() {}\n").unwrap();
    settle_index(&sub);
    assert!(!repo.repo().join(DEFAULT_INDEX_DIR).exists());
    let args: &[&str] = match case {
        "explore" => &["explore", "alpha", "-p", "sub"],
        "node" => &["node", "alpha", "-p", "sub"],
        "suspects" => &["suspects", "-p", "sub"],
        _ => unreachable!(),
    };
    let server = Server::new(repo.dir.join("state"));
    let node = case == "node";
    if node {
        assert_server_running(&server, &repo.repo(), false);
    }
    let start = started(&server, &repo.repo(), &sub, args);
    assert_eq!(start.status.code(), Some(0), "{}", String::from_utf8_lossy(&start.stderr));
    if node {
        assert_server_running(&server, &repo.repo(), true);
    }
    let project = ::tool_support::project::IndexedProject::open(&sub).unwrap();
    let result = match case {
        "explore" => {
            let args = serde_json::json!({"query": "alpha"});
            ::tool_explore::handlers::explore::handle_explore(&project, args.as_object().unwrap(), None)
        }
        "node" => {
            let args = serde_json::json!({"symbol": "alpha", "includeCode": true});
            ::tool_node::handlers::node::handle_node(&project, args.as_object().unwrap(), None)
        }
        _ => suspects_answer.unwrap(),
    };
    assert!(!result.is_error, "{result:?}");
    let expected = format!("{}\n", result.content[0].text);
    let output = server.command(&repo.repo()).args(args).output().unwrap();
    assert_eq!(output.status.code(), Some(0), "{}", String::from_utf8_lossy(&output.stderr));
    let text = String::from_utf8(output.stdout).unwrap();
    for answer in [&String::from_utf8_lossy(&start.stdout).into_owned(), &text] {
        assert!(!answer.contains("isn't indexed with Ting, and"), "{answer}");
        assert!(!answer.contains("isn't indexed with Ting yet"), "{answer}");
    }
    assert_eq!(masked(&text), masked(&expected));
}

#[cfg(unix)]
struct RestorePermissions(PathBuf, std::fs::Permissions);

#[cfg(unix)]
impl Drop for RestorePermissions {
    fn drop(&mut self) {
        let _ = std::fs::set_permissions(&self.0, self.1.clone());
    }
}

#[cfg(unix)]
pub(super) fn unopenable_index_case(case: &str) {
    use std::os::unix::fs::PermissionsExt;

    let _slot = process_slot(false);
    let project = fixture();
    let db = project.root().join(DEFAULT_INDEX_DIR).join(DATABASE_FILENAME);
    let permissions = std::fs::metadata(&db).unwrap().permissions();
    let _restore = RestorePermissions(db.clone(), permissions);
    std::fs::set_permissions(&db, std::fs::Permissions::from_mode(0o000)).unwrap();
    let server = Server::outside_root();
    let (args, prefix): (&[&str], &str) = match case {
        "explore" => (&["explore", "alpha"], "✗ Explore failed: "),
        "node" => (&["node", "alpha"], "✗ Node lookup failed: "),
        "suspects" => (&["suspects"], "✗ suspects failed: "),
        _ => unreachable!(),
    };
    let output = server.command(project.root()).env("CCTING_UNICODE", "1").env("NO_COLOR", "1")
        .args(args).output().unwrap();
    let stdout = String::from_utf8(output.stdout).unwrap();
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert_eq!(output.status.code(), Some(1), "stdout: {stdout:?}; stderr: {stderr:?}");
    assert_eq!(stdout, "", "stderr: {stderr:?}");
    let reason = stderr.strip_prefix(prefix).and_then(|text| text.strip_suffix('\n'))
        .expect("stderr must have the command prefix and a final newline");
    assert!(!reason.is_empty(), "stderr: {stderr:?}");
    assert!(!reason.contains('\n'), "stderr: {stderr:?}");
    assert!(!reason.starts_with("Error:"), "stderr: {stderr:?}");
    assert!(!stderr.contains("Retry"), "stderr: {stderr:?}");
}
