// codechi:test rit
use super::{
    grep_error::GrepError, grep_options::GrepOptions, search_index_text::search_index_text,
};
use crate::project::test_project::TestProject;
use ::shared::Language;
#[cfg(unix)]
use std::os::unix::fs::symlink;

#[test]
fn zit_search_answers_match_ripgrep() {
    let long_prefix = concat!(
        "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
        "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
    );
    let long_line = format!("{long_prefix}😀needle\n");
    let newline_error = "the literal \"\\n\" is not allowed in a regex\n\nConsider enabling multiline mode with the --multiline flag (or -U for short).\nWhen multiline mode is enabled, new line characters can be matched.";
    let lookaround = "error: look-around, including look-ahead and look-behind, is not supported\n\nConsider enabling PCRE2 with the --pcre2 flag, which can handle backreferences\nand look-around.";
    let backref = "regex parse error:\n    (?:(a)\\1)\n          ^^\nerror: backreferences are not supported\n\nConsider enabling PCRE2 with the --pcre2 flag, which can handle backreferences\nand look-around.";
    // (label, indexed path, bytes or missing, pattern, fixed, ignore case, hit text/column/surrogate, error)
    let rows: Vec<(
        &str,
        &str,
        Option<&[u8]>,
        &str,
        bool,
        bool,
        Option<(&str, u32, Option<u16>)>,
        Option<String>,
    )> = vec![
        (
            "lookahead",
            "a",
            Some(b"ab\n"),
            "(?=a)a",
            false,
            false,
            None,
            Some(format!(
                "regex parse error:\n    (?:(?=a)a)\n       ^^^\n{lookaround}"
            )),
        ),
        (
            "lookbehind",
            "a",
            Some(b"ab\n"),
            "(?<=a)b",
            false,
            false,
            None,
            Some(format!(
                "regex parse error:\n    (?:(?<=a)b)\n       ^^^^\n{lookaround}"
            )),
        ),
        (
            "backreference",
            "a",
            Some(b"aa\n"),
            r"(a)\1",
            false,
            false,
            None,
            Some(backref.into()),
        ),
        (
            "size refusal",
            "a",
            Some(b"a\n"),
            r"\w{10000}",
            false,
            false,
            None,
            Some("compiled regex exceeds size limit of 104857600".into()),
        ),
        (
            "unicode letters",
            "a",
            Some("é 5 $\n".as_bytes()),
            r"\p{L}",
            false,
            false,
            Some(("é 5 $", 0, None)),
            None,
        ),
        (
            "unicode numbers",
            "a",
            Some("é 5 $\n".as_bytes()),
            r"\p{N}",
            false,
            false,
            Some(("é 5 $", 2, None)),
            None,
        ),
        (
            "orphans boundaries",
            "a",
            Some("éfoo foo5 foo$ foo ba$r!\n".as_bytes()),
            r"(?:^|[^\p{L}\p{N}_$])(?:foo|ba\$r)(?:[^\p{L}\p{N}_$]|$)",
            false,
            false,
            Some(("éfoo foo5 foo$ foo ba$r!", 14, None)),
            None,
        ),
        (
            "case accent",
            "a",
            Some("É é ß K K\n".as_bytes()),
            "é",
            false,
            true,
            Some(("É é ß K K", 0, None)),
            None,
        ),
        (
            "case sharp s",
            "a",
            Some("É é ß K K\n".as_bytes()),
            "SS",
            false,
            true,
            None,
            None,
        ),
        (
            "case kelvin",
            "a",
            Some("É é ß K K\n".as_bytes()),
            "k",
            false,
            true,
            Some(("É é ß K K", 6, None)),
            None,
        ),
        (
            "fixed metacharacter",
            "a",
            Some(b"a.b axb\n"),
            "a.b",
            true,
            false,
            Some(("a.b axb", 0, None)),
            None,
        ),
        (
            "fixed case",
            "a",
            Some(b"A.B axb\n"),
            "a.b",
            true,
            true,
            Some(("A.B axb", 0, None)),
            None,
        ),
        (
            "fixed negative",
            "a",
            Some(b"axb\n"),
            "a.b",
            true,
            false,
            None,
            None,
        ),
        (
            "fixed case negative",
            "a",
            Some(b"AXB\n"),
            "a.b",
            true,
            true,
            None,
            None,
        ),
        (
            "invalid bytes",
            "a",
            Some(b"x\xff\xfe needle\n"),
            "needle",
            false,
            false,
            Some(("x�� needle", 4, None)),
            None,
        ),
        (
            "invalid bytes interpreted as utf16le",
            "a",
            Some(b"\xff\xfe needle\n"),
            "needle",
            false,
            false,
            None,
            None,
        ),
        (
            "crlf anchor",
            "a",
            Some(b"a\r\n"),
            "a$",
            false,
            false,
            None,
            None,
        ),
        (
            "crlf text",
            "a",
            Some(b"a\r\n"),
            "a",
            false,
            false,
            Some(("a", 0, None)),
            None,
        ),
        (
            "escaped newline",
            "a",
            Some(b"a\nb\n"),
            r"\n",
            false,
            false,
            None,
            Some(newline_error.into()),
        ),
        (
            "newline class",
            "a",
            Some(b"a\nb\n"),
            r"[\n]",
            false,
            false,
            None,
            Some(newline_error.into()),
        ),
        (
            "line end whitespace",
            "a",
            Some(b"a\n"),
            r"\s",
            false,
            false,
            None,
            None,
        ),
        (
            "real newline",
            "a",
            Some(b"a\nb\n"),
            "a\nb",
            false,
            false,
            None,
            Some(newline_error.into()),
        ),
        (
            "fixed real newline",
            "a",
            Some(b"a\nb\n"),
            "a\nb",
            true,
            false,
            None,
            Some(newline_error.into()),
        ),
        (
            "empty pattern terminated",
            "a",
            Some(b"a\n"),
            "",
            false,
            false,
            Some(("a", 0, None)),
            None,
        ),
        (
            "empty pattern unterminated",
            "a",
            Some(b"a"),
            "",
            false,
            false,
            Some(("a", 0, None)),
            None,
        ),
        ("empty file", "a", Some(b""), "", false, false, None, None),
        (
            "unterminated",
            "a",
            Some(b"needle"),
            "needle",
            false,
            false,
            Some(("needle", 0, None)),
            None,
        ),
        (
            "nul",
            "a",
            Some(b"a\0needle\n"),
            "needle",
            false,
            false,
            Some(("a\0needle", 2, None)),
            None,
        ),
        (
            "two matches",
            "a",
            Some(b"needle needle\n"),
            "needle",
            false,
            false,
            Some(("needle needle", 0, None)),
            None,
        ),
        (
            "utf8 bom",
            "a",
            Some(b"\xef\xbb\xbfneedle\n"),
            "needle",
            false,
            false,
            Some(("needle", 0, None)),
            None,
        ),
        (
            "utf16le bom",
            "a",
            Some(b"\xff\xfen\0e\0e\0d\0l\0e\0\n\0"),
            "needle",
            false,
            false,
            Some(("needle", 0, None)),
            None,
        ),
        (
            "utf16be bom",
            "a",
            Some(b"\xfe\xff\0n\0e\0e\0d\0l\0e\0\n"),
            "needle",
            false,
            false,
            Some(("needle", 0, None)),
            None,
        ),
        (
            "lone carriage return",
            "a",
            Some(b"a\rneedle\n"),
            "needle",
            false,
            false,
            Some(("a\rneedle", 2, None)),
            None,
        ),
        (
            "cut surrogate",
            "a",
            Some(long_line.as_bytes()),
            "needle",
            false,
            false,
            Some((long_prefix, 161, Some(0xd83d))),
            None,
        ),
        (
            "astral column",
            "a",
            Some("😀needle\n".as_bytes()),
            "needle",
            false,
            false,
            Some(("😀needle", 2, None)),
            None,
        ),
        (
            "lossy indexed name missing",
            "nonutf8-�",
            None,
            "needle",
            false,
            false,
            None,
            None,
        ),
    ];
    // One project holds every row's file, each at its own path, and each row searches only its own.
    let paths: Vec<_> = rows
        .iter()
        .enumerate()
        .map(|(index, row)| format!("row{index}-{}", row.1))
        .collect();
    let files: Vec<_> = paths
        .iter()
        .map(|path| (path.as_str(), Language::Typescript, 0))
        .collect();
    let p = TestProject::new("grep-rg-answer", &files, false);
    for (path, row) in paths.iter().zip(&rows) {
        if let Some(bytes) = row.2 {
            std::fs::write(p.root().join(path), bytes).unwrap();
        }
    }
    let project = p.open();
    let mut failures = Vec::new();
    for (path, (label, _, bytes, pattern, fixed, ignore_case, hit, error)) in paths.iter().zip(rows)
    {
        let path = path.as_str();
        let opts = GrepOptions {
            fixed,
            ignore_case,
            focus: Some(vec![path.to_owned()]),
            ..Default::default()
        };
        let actual = search_index_text(&project, pattern, &opts);
        let mismatch = match (actual, error) {
            (Err(GrepError::Pattern(actual)), Some(expected)) if actual == expected => None,
            (Ok(actual), None) => {
                let hits: Vec<_> = actual
                    .hits
                    .iter()
                    .map(|h| {
                        (
                            h.path.as_str(),
                            h.line,
                            h.text.as_str(),
                            h.column,
                            h.cut_surrogate,
                        )
                    })
                    .collect();
                let expected: Vec<_> = hit
                    .into_iter()
                    .map(|(text, column, surrogate)| (path, 1, text, Some(column), surrogate))
                    .collect();
                let truncated = usize::from(bytes.is_none());
                if hits == expected && actual.truncated.files == truncated {
                    None
                } else {
                    Some(format!(
                        "hits={hits:?}, truncated.files={} (expected {expected:?}, {truncated})",
                        actual.truncated.files
                    ))
                }
            }
            (actual, expected) => Some(format!("got {actual:?}, expected Pattern({expected:?})")),
        };
        if let Some(mismatch) = mismatch {
            failures.push(format!("{label}: {mismatch}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn zit_scope_is_segment_aware_and_scope_check_precedes_focus() {
    let p = TestProject::new(
        "grep-scope",
        &[
            ("src/a", Language::Typescript, 0),
            ("src/ab", Language::Typescript, 0),
        ],
        false,
    );
    let opts = GrepOptions {
        in_prefix: Some("src/a".into()),
        focus: Some(vec!["elsewhere".into()]),
        ..Default::default()
    };
    let result = search_index_text(&p.open(), "hit", &opts).unwrap();
    assert_eq!(result.files_searched, 0);
    assert!(result.hits.is_empty());
    let opts = GrepOptions {
        in_prefix: Some("src/abc".into()),
        ..Default::default()
    };
    match search_index_text(&p.open(), "hit", &opts) {
        Err(GrepError::Scope(message)) => assert_eq!(
            message,
            "nothing indexed under \"src/abc/\" (or any path prefix)"
        ),
        _ => panic!("expected Scope"),
    }
}

#[test]
fn zit_invalid_pattern_is_v8_error_before_the_search_and_fixed_is_literal() {
    let p = TestProject::new("grep-pattern", &[("a", Language::Typescript, 0)], false);
    std::fs::write(p.root().join("a"), "(\n").unwrap();
    let opts = GrepOptions {
        ignore_case: true,
        ..Default::default()
    };
    match search_index_text(&p.open(), "(", &opts) {
        Err(GrepError::Pattern(message)) => assert_eq!(
            message,
            "Invalid regular expression: /(/i: Unterminated group"
        ),
        _ => panic!("expected Pattern"),
    }
    let result = search_index_text(
        &p.open(),
        "(",
        &GrepOptions {
            fixed: true,
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(result.hits.len(), 1);
}

#[test]
fn zit_focus_cap_case_and_utf16_column_apply_to_real_search() {
    let p = TestProject::new(
        "grep-hits",
        &[
            ("src/a", Language::Typescript, 0),
            ("src/b", Language::Typescript, 0),
            ("other", Language::Typescript, 0),
        ],
        false,
    );
    std::fs::create_dir_all(p.root().join("src")).unwrap();
    std::fs::write(p.root().join("src/a"), "é😀Needle\nneedle\n").unwrap();
    std::fs::write(p.root().join("src/b"), "NEEDLE\n").unwrap();
    std::fs::write(p.root().join("other"), "needle\n").unwrap();
    let opts = GrepOptions {
        focus: Some(vec!["src".into()]),
        ignore_case: true,
        max_hits: 1,
        ..Default::default()
    };
    let result = search_index_text(&p.open(), "needle", &opts).unwrap();
    assert_eq!(result.files_searched, 2);
    assert_eq!(result.hits.len(), 1);
    assert_eq!(result.hits[0].path, "src/a");
    assert_eq!(result.hits[0].column, Some(3));
    assert_eq!(result.truncated.hits, 2);
    assert_eq!(result.truncated.files, 0);
    let empty = search_index_text(
        &p.open(),
        "needle",
        &GrepOptions {
            focus: Some(vec![]),
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(empty.files_searched, 0);
    assert!(empty.hits.is_empty());
}

#[test]
fn zit_scoped_directory_excludes_a_matching_sibling_with_the_same_prefix() {
    let p = TestProject::new(
        "grep-scope-segments",
        &[
            ("src/a/x", Language::Typescript, 0),
            ("src/ab/y", Language::Typescript, 0),
        ],
        false,
    );
    std::fs::create_dir_all(p.root().join("src/a")).unwrap();
    std::fs::create_dir_all(p.root().join("src/ab")).unwrap();
    std::fs::write(p.root().join("src/a/x"), "needle\n").unwrap();
    std::fs::write(p.root().join("src/ab/y"), "needle\n").unwrap();
    let opts = GrepOptions {
        in_prefix: Some("src/a".into()),
        ..Default::default()
    };
    let result = search_index_text(&p.open(), "needle", &opts).unwrap();
    assert_eq!(result.files_searched, 1);
    assert_eq!(result.hits.len(), 1);
    assert_eq!(result.hits[0].path, "src/a/x");
}

#[test]
fn zit_scoped_prefix_also_matches_an_indexed_file_at_the_exact_path() {
    let p = TestProject::new(
        "grep-scope-exact",
        &[
            ("src/a", Language::Typescript, 0),
            ("src/ab/y", Language::Typescript, 0),
        ],
        false,
    );
    std::fs::create_dir_all(p.root().join("src/ab")).unwrap();
    std::fs::write(p.root().join("src/a"), "needle\n").unwrap();
    std::fs::write(p.root().join("src/ab/y"), "needle\n").unwrap();
    let opts = GrepOptions {
        in_prefix: Some("src/a".into()),
        ..Default::default()
    };
    let result = search_index_text(&p.open(), "needle", &opts).unwrap();
    assert_eq!(result.files_searched, 1);
    assert_eq!(result.hits.len(), 1);
    assert_eq!(result.hits[0].path, "src/a");
}

#[cfg(unix)]
#[test]
fn zit_unreadable_indexed_file_counts_as_truncated() {
    use std::os::unix::fs::PermissionsExt;

    let uid = std::process::Command::new("id").arg("-u").output().unwrap();
    assert!(uid.status.success());
    if String::from_utf8(uid.stdout).unwrap().trim() == "0" {
        eprintln!("skipping: root can read chmod 000 files");
        return;
    }
    let p = TestProject::new(
        "grep-unreadable",
        &[
            ("ok", Language::Typescript, 0),
            ("unreadable", Language::Typescript, 0),
        ],
        false,
    );
    std::fs::write(p.root().join("ok"), "needle\n").unwrap();
    let blocked = p.root().join("unreadable");
    std::fs::write(&blocked, "needle\n").unwrap();
    std::fs::set_permissions(&blocked, std::fs::Permissions::from_mode(0o000)).unwrap();
    let result = search_index_text(&p.open(), "needle", &GrepOptions::default());
    std::fs::set_permissions(&blocked, std::fs::Permissions::from_mode(0o600)).unwrap();
    let result = result.unwrap();
    assert_eq!(result.files_searched, 2);
    assert_eq!(result.truncated.files, 1);
    assert_eq!(result.hits.len(), 1);
    assert_eq!(result.hits[0].path, "ok");
}

#[cfg(unix)]
#[test]
fn zit_missing_and_external_symlinks_count_as_truncated_files() {
    let p = TestProject::new(
        "grep-skipped",
        &[
            ("ok", Language::Typescript, 0),
            ("missing", Language::Typescript, 0),
            ("escape", Language::Typescript, 0),
        ],
        false,
    );
    let outside = ::shared::test_support::TempDir::new("grep-outside-index");
    std::fs::write(p.root().join("ok"), "needle\n").unwrap();
    std::fs::write(outside.join("secret"), "needle\n").unwrap();
    symlink(outside.join("secret"), p.root().join("escape")).unwrap();
    let result = search_index_text(&p.open(), "needle", &GrepOptions::default()).unwrap();
    assert_eq!(result.files_searched, 3);
    assert_eq!(result.truncated.files, 2);
    assert_eq!(result.hits.len(), 1);
    assert_eq!(result.hits[0].path, "ok");
}
