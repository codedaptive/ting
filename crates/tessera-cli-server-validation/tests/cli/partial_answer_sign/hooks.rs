use super::*;

pub(super) fn zit_cli_partial_implementations_error_has_no_sign() {
    let fixture = shape_project();
    git(fixture.root(), &["sparse-checkout", "set", "inside"]);
    settle_index(fixture.root());
    let result = run(fixture.root(), "implementations", &["Shape", "--not-an-option"]);
    assert_eq!(result.code, 1, "{result:?}");
    assert!(!result.out.contains(PARTIAL_INDEX_SIGN));
    assert!(!result.err.contains(PARTIAL_INDEX_SIGN));
}

pub(super) fn zit_cli_partial_error_has_no_sign() {
    let fixture = project();
    git(fixture.root(), &["sparse-checkout", "set", "inside"]);
    settle_index(fixture.root());
    let result = run(fixture.root(), "grep", &["["]);
    assert_eq!(result.code, 1, "{result:?}");
    assert!(!result.out.contains(PARTIAL_INDEX_SIGN));
    assert!(!result.err.contains(PARTIAL_INDEX_SIGN));
}

fn hook(root: &Path) -> Answer {
    let _slot = crate::process_slot::process_slot(false);
    let server = crate::cli_server::Server::outside_root();
    crate::cli_server::started(&server, root, root, &["suspects", "-p", root.to_str().unwrap()]);
    let mut child = server.command(root).arg("prompt-hook")
        .env_remove("CCTING_NO_PROMPT_HOOK").env_remove("CCTING_PROMPT_HOOK")
        .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    if let Err(e) = child.stdin.take().unwrap().write_all(br#"{"prompt":"how does alpha work?"}"#) {
        // If the hook has already exited when this write runs, it fails with BrokenPipe; its output is checked.
        assert_eq!(e.kind(), std::io::ErrorKind::BrokenPipe, "stdin write: {e}");
    }
    let output = child.wait_with_output().unwrap();
    Answer {
        code: output.status.code().unwrap(),
        out: String::from_utf8(output.stdout).unwrap(),
        err: String::from_utf8(output.stderr).unwrap(),
    }
}

fn hook_case(long: bool) {
    let fixture = if long {
        project_with_source(
            &format!("pub fn alpha() {{ /* {} */ }}\n", "x".repeat(10_000)),
            true,
            false,
            &[symbol("alpha", NodeKind::Function, "alpha", "inside/a.rs", 1)],
            &[],
        )
    } else {
        project()
    };
    let full = hook(fixture.root());
    assert_eq!(full.code, 0, "{full:?}");
    assert!(full.out.contains("<ccting_context"), "{full:?}");
    assert!(!full.out.contains(PARTIAL_INDEX_SIGN));
    if long {
        let body = full.out.split_once(">\n").unwrap().1;
        let before_truncation = body
            .split_once("\n…(truncated; call explore for the rest)")
            .unwrap()
            .0;
        assert_eq!(before_truncation.encode_utf16().count(), 9_000);
    }
    git(fixture.root(), &["sparse-checkout", "set", "inside"]);
    settle_index(fixture.root());
    let sparse = hook(fixture.root());
    assert_eq!(sparse.code, 0, "{sparse:?}");
    assert_eq!(sparse.err, full.err);
    if long {
        let body = sparse.out.split_once(">\n").unwrap().1;
        assert!(body.starts_with(&format!("{PARTIAL_INDEX_SIGN}\n\n")));
        let before_truncation = body
            .split_once("\n…(truncated; call explore for the rest)")
            .unwrap()
            .0;
        assert_eq!(before_truncation.encode_utf16().count(), 9_000);
    } else {
        assert_eq!(
            masked(&sparse.out),
            masked(&full.out.replacen(">\n", &format!(">\n{PARTIAL_INDEX_SIGN}\n\n"), 1))
        );
    }
}
pub(super) fn zit_cli_partial_hook() {
    hook_case(false);
}
pub(super) fn zit_cli_partial_hook_over_cap() {
    hook_case(true);
}
