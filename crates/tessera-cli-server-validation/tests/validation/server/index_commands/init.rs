use super::*;

pub(super) fn validation_ansi_uninit_warning_and_no_color_override() {
    let _slot = process_slot(false);
    let p = Project::new();
    let plain = color_output(&p, &["--no-color", "uninit"]);
    assert!(plain.status.success());
    assert_eq!(String::from_utf8(plain.stdout).unwrap(), format!("⚠ Ting is not initialized in {}\n", p.0.display()));
    let colored = color_output(&p, &["--color", "uninit"]);
    assert!(colored.status.success());
    assert_eq!(String::from_utf8(colored.stdout).unwrap(), format!("\x1b[33m⚠\x1b[0m Ting is not initialized in {}\n", p.0.display()));
}

pub(super) fn validation_ansi_index_error_and_default_pipe() {
    let _slot = process_slot(false);
    let p = Project::new();
    let plain = color_output(&p, &["index"]);
    assert_eq!(plain.status.code(), Some(1));
    assert_eq!(String::from_utf8(plain.stderr).unwrap(), format!("✗ Ting not initialized in {}\n", p.0.display()));
    let colored = color_output(&p, &["--color", "index"]);
    assert_eq!(colored.status.code(), Some(1));
    assert_eq!(String::from_utf8(colored.stderr).unwrap(), format!("\x1b[31m✗\x1b[0m Ting not initialized in {}\n", p.0.display()));
}

pub(super) fn validation_ansi_daemon_info_and_no_color_override() {
    let _slot = process_slot(false);
    let p = Project::new();
    let plain = color_output(&p, &["--no-color", "daemon"]);
    assert!(plain.status.success());
    assert_eq!(String::from_utf8(plain.stdout).unwrap(), "ℹ No Ting server running.\n");
    let colored = color_output(&p, &["--color", "daemon"]);
    assert!(colored.status.success());
    assert_eq!(String::from_utf8(colored.stdout).unwrap(), "\x1b[34mℹ\x1b[0m No Ting server running.\n");
}

pub(super) fn validation_init_with_closed_stdin_builds_by_default_and_legacy_index_is_ignored() {
    let _slot = process_slot(false);
    for flags in [vec!["init", "--yes"], vec!["init", "-yi"]] {
        let p = Project::new(); p.source("alpha");
        let r = p.run(&flags); assert_eq!(r.0, 0, "{}", r.1);
        assert!(r.1.contains("Initialized in"), "{}", r.1);
        assert!(p.names().iter().any(|n| n == "alpha"));
        let again = p.run(&["init", "--yes"]); assert_eq!(again.0, 0);
        assert!(again.1.contains("Already initialized"));
        assert!(again.1.contains(&format!("\"{PROGRAM_NAME} index\"")));
    }
}

pub(super) fn validation_explicit_uninitialized_index_path_never_rebuilds_its_initialized_parent() {
    let _slot = process_slot(false);
    let p = Project::new(); p.init();
    let child = p.0.join("child"); std::fs::create_dir_all(&child).unwrap();
    let db = database_path(&p.0); let before = std::fs::metadata(&db).unwrap().modified().unwrap();
    let r = p.run(&["index", child.to_str().unwrap(), "--quiet"]);
    assert_eq!(r.0, 1, "{}", r.1);
    assert!(r.1.contains(&format!("not initialized in {}", child.display())), "{}", r.1);
    assert!(r.1.contains(p.0.to_str().unwrap()));
    assert_eq!(std::fs::metadata(db).unwrap().modified().unwrap(), before);
    assert!(!child.join(DEFAULT_INDEX_DIR).exists());
}

pub(super) fn validation_explicit_initialized_and_bare_index_rebuild_the_selected_project() {
    let _slot = process_slot(false);
    let p = Project::new(); p.init(); p.source("replacement");
    let r = p.run(&["index", p.0.to_str().unwrap(), "--quiet"]);
    assert_eq!(r, (0, String::new()));
    assert!(p.names().iter().any(|n| n == "replacement"));
    assert!(!p.names().iter().any(|n| n == "alpha"));
    let child = p.0.join("child"); std::fs::create_dir_all(&child).unwrap();
    let r = run(&child, &p.0.join("state"), &["index", "--quiet"]);
    assert_eq!(r, (0, String::new()));
    assert!(!p.0.join(DEFAULT_INDEX_DIR).join("rebuild.pid").exists());
    assert!(!p.0.join(DEFAULT_INDEX_DIR).join("writer.pid").exists());
}

pub(super) fn validation_schema_less_ancestor_never_hijacks_cli_guidance_and_init_repairs_empty_file() {
    let _slot = process_slot(false);
    let p = Project::new(); p.source("alpha");
    let db = database_path(&p.0); std::fs::create_dir_all(db.parent().unwrap()).unwrap();
    std::fs::write(&db, b"").unwrap();
    let child = p.0.join("child"); std::fs::create_dir_all(&child).unwrap();
    let r = run(&child, &p.0.join("state"), &["index"]);
    assert_eq!(r.0, 1); assert!(r.1.contains(&format!("not initialized in {}", child.display())), "{}", r.1);
    assert!(r.1.contains(&format!("{PROGRAM_NAME} init")));
    assert!(!r.1.contains("no such table"));
    let r = p.run(&["init", "--yes"]); assert_eq!(r.0, 0, "{}", r.1);
    assert!(r.1.contains("without the Ting schema"), "{}", r.1);
    assert!(!r.1.contains("Already initialized"));
    assert!(p.names().iter().any(|n| n == "alpha"));
}

pub(super) fn validation_init_refuses_foreign_file_without_modifying_it_and_refuses_filesystem_root() {
    let _slot = process_slot(false);
    let p = Project::new(); let db = database_path(&p.0);
    std::fs::create_dir_all(db.parent().unwrap()).unwrap(); std::fs::write(&db, b"hello").unwrap();
    let r = p.run(&["init", "--yes"]); assert_eq!(r.0, 1);
    assert!(r.1.contains("is not a SQLite database"), "{}", r.1);
    assert_eq!(std::fs::read(db).unwrap(), b"hello");
    let r = p.run(&["init", "/", "--yes"]); assert_eq!(r.0, 1);
    assert!(r.1.contains("Refusing to initialize"), "{}", r.1);
    let r = p.run(&["index", "/", "--quiet"]); assert_eq!(r.0, 1);
    assert!(r.1.contains("the filesystem root"));
}
