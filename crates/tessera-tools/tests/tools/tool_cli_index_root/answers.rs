use super::*;

pub(super) fn zit_answer_call_answers_from_the_cli_root_with_no_worktree_notice() {
    let tmp = TempDir::new("cli-root-worktree");
    let main = tmp.join("main");
    let linked = linked_worktree(&main);
    let cli_root = linked.join("sub");
    fs::create_dir_all(&cli_root).unwrap();
    fs::write(cli_root.join("cli.ts"), "export const cli = 1;\n").unwrap();
    index(&cli_root);

    let notice = "results below come from a different git worktree";
    let mut previous = None;
    for (form, present, absent, has_notice) in [
        (Form::Bare, "main.ts", "cli.ts", true),
        (Form::Session, "main.ts", "cli.ts", true),
        (Form::CliRoot, "cli.ts", "main.ts", false),
    ] {
        let text = answer(
            "files",
            form,
            &linked,
            &main,
            &cli_root,
            json!({}),
        );
        assert!(
            text.contains(present) && !text.contains(absent),
            "{form:?}: {text}"
        );
        assert_eq!(text.contains(notice), has_notice, "{form:?}: {text}");
        if matches!(form, Form::Session) {
            assert_eq!(previous.as_ref(), Some(&text));
        }
        previous = Some(text);
    }
}

pub(super) fn zit_status_keeps_its_worktree_warning_on_a_cli_root() {
    let tmp = TempDir::new("cli-root-status");
    let main = tmp.join("main");
    let linked = linked_worktree(&main);
    let ordinary = answer(
        "status",
        Form::Session,
        &linked,
        &main,
        &main,
        json!({}),
    );
    let cli = answer(
        "status",
        Form::CliRoot,
        &linked,
        &main,
        &main,
        json!({}),
    );
    let warning = "different git working tree";
    assert!(
        cli.lines()
            .any(|line| line.starts_with("> ⚠ ") && line.contains(warning)),
        "{cli}"
    );
    assert!(
        ordinary
            .lines()
            .any(|line| line.starts_with("> ⚠ ") && line.contains(warning)),
        "{ordinary}"
    );
}

pub(super) fn zit_grep_answers_from_the_cli_root() {
    let tmp = TempDir::new("cli-root-grep");
    let root = tmp.join("repo");
    fs::create_dir_all(&root).unwrap();
    git(&root, &["init", "-q"]);
    fs::write(
        root.join("root.ts"),
        "export const root = 'sharedneedle';\n",
    )
    .unwrap();
    index(&root);
    let sub = root.join("sub");
    fs::create_dir_all(&sub).unwrap();
    fs::write(
        sub.join("inner.ts"),
        "export const inner = 'sharedneedle';\n",
    )
    .unwrap();
    index(&sub);

    for (form, present, absent) in [
        (Form::Bare, "inner.ts", "root.ts"),
        (Form::Session, "inner.ts", "root.ts"),
        (Form::CliRoot, "root.ts", "inner.ts"),
    ] {
        let text = answer(
            "grep",
            form,
            &root.join("sub/deep/missing"),
            &root,
            &root,
            json!({"pattern": "sharedneedle"}),
        );
        assert!(
            text.contains(present) && !text.contains(absent),
            "{form:?}: {text}"
        );
    }
}
