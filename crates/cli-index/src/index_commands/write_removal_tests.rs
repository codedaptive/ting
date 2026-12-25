// codechi:test rit
use super::write_removal::write_removal;
use ::builder::RemoveAnswer;
use ::shared::test_support::TempDir;

#[test]
fn rit_a_removal_answer_names_what_stayed_before_its_summary() {
    let tmp = TempDir::new("cli-uninit-removal");
    let root = tmp.path.display();
    let g = ::cli_support::Glyphs { colors: ::cli_support::ANSI_COLORS, ..::cli_support::UNICODE_GLYPHS };
    let kept = |answer: RemoveAnswer| RemoveAnswer {
        kept: vec![".gitignore".into(), "ccting.db".into()],
        kept_reasons: [(".gitignore".into(), "editedGitignore".into()), ("ccting.db".into(), "foreign".into())].into(),
        ..answer
    };
    let removed = RemoveAnswer { removed: true, ..RemoveAnswer::default() };
    let kept_lines = "\x1b[33m⚠\x1b[0m Kept .gitignore (editedGitignore)\n\x1b[33m⚠\x1b[0m Kept ccting.db (foreign)\n";
    let link_line = "\x1b[34mℹ\x1b[0m Removed the link .ccting; its target was left in place\n";
    let rows = [
        ("removed", removed.clone(), format!("\x1b[32m✓\x1b[0m Removed Ting from {root}\n")),
        ("kept and unlinked", kept(RemoveAnswer { unlinked: vec![".ccting".into()], ..removed }),
            format!("{kept_lines}{link_line}\x1b[32m✓\x1b[0m Removed Ting's files from {root}; the kept entries stay\n")),
        ("not removed", RemoveAnswer::default(), format!("\x1b[33m⚠\x1b[0m Ting is not initialized in {root}\n")),
    ];
    for (name, answer, expected) in rows {
        let mut out = Vec::new();
        write_removal(&tmp.path, &answer, &g, &mut out).unwrap();
        assert_eq!(String::from_utf8(out).unwrap(), expected, "{name}");
    }
}
