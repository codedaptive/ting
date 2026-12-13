use super::*;

#[cfg(unix)]
#[test]
fn unreadable_indexed_file_counts_as_truncated() {
    use std::os::unix::fs::PermissionsExt;

    let uid = std::process::Command::new("id").arg("-u").output().unwrap();
    assert!(uid.status.success());
    if String::from_utf8(uid.stdout).unwrap().trim() == "0" {
        eprintln!("skipping: root can read chmod 000 files");
        return;
    }
    let p = TestProject::new(
        "grep-unreadable",
        &[("ok", Language::Typescript, 0), ("unreadable", Language::Typescript, 0)],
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
fn missing_and_external_symlinks_count_as_truncated_files() {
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
