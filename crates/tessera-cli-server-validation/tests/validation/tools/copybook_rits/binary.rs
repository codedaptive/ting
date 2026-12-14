use super::*;

pub(super) fn context(repo: &IndexedRepo, query: &str) -> String {
    let binary = crate::process::State::new(&repo.root().join("state"));
    let output = binary.command(repo.root())
        .env_remove(::server_core_allowlist::allowlist::MCP_TOOLS_ENV)
        .arg("context")
        .arg(query)
        .arg("-p")
        .arg(repo.root())
        .args(["--format", "markdown"])
        .output()
        .unwrap();
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}
