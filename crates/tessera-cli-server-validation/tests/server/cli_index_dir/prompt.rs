use super::*;

fn prompt_hook(server: &Server, root: &Path) -> String {
    // Names a symbol of each index, so a hook that reads the default folder instead of `.custom` answers, unless a
    // rebuild holds the default folder.
    let prompt = "where are customOnly and defaultOnly defined";
    let output = crate::input::with_input(
        server.command(root).env("CCTING_DIR", ".custom").arg("prompt-hook"),
        json!({"prompt": prompt, "cwd": root}).to_string().as_bytes(),
    );
    assert_eq!(output.status.code(), Some(0));
    assert!(output.stderr.is_empty(), "{}", String::from_utf8_lossy(&output.stderr));
    String::from_utf8(output.stdout).unwrap()
}

pub(super) fn prompt_folder_case(custom: bool, has_answer: bool) {
    let _slot = process_slot(false);
    let fixture = Fixture::new(custom);
    let server = fixture.start();
    let answer = prompt_hook(&server, &fixture.root);
    if has_answer {
        assert!(answer.contains("custom_only.ts"), "{answer}");
    } else {
        assert!(answer.is_empty(), "{answer}");
    }
}

pub(super) fn prompt_rebuild_case(folder: &str, has_answer: bool) {
    let _slot = process_slot(false);
    let mut fixture = Fixture::new(true);
    let server = fixture.start();
    fixture.locks.push(hold(&fixture.root, folder, REBUILD_LOCK_FILE));
    let answer = prompt_hook(&server, &fixture.root);
    if has_answer {
        assert!(answer.contains("custom_only.ts"), "{answer}");
    } else {
        assert!(answer.is_empty(), "{answer}");
    }
}

pub(super) fn nav_rebuild_case(folder: &str, has_warning: bool) {
    let _slot = process_slot(false);
    let mut fixture = Fixture::new(true);
    let server = fixture.start();
    fixture.locks.push(hold(&fixture.root, folder, REBUILD_LOCK_FILE));
    let output = server.command(&fixture.root).env("CCTING_DIR", ".custom").arg("files").output().unwrap();
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert_eq!(output.status.code(), Some(0), "{stderr}");
    assert_eq!(stderr.lines().any(|line| line.contains("An index rebuild") && line.contains("is running in another process")), has_warning, "{stderr}");
}
