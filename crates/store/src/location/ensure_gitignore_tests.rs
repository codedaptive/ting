// codechi:test zit
//! Generated defaults upgrade; current defaults and user files remain byte-for-byte intact.

use super::ensure_gitignore::ensure_gitignore;
use crate::test_dir::TestDir;

const DEFAULT: &str = "# Ting data files — local to each machine, not for committing; `*` ignores this folder, this file included.\n*\n";

#[test]
fn writes_the_exact_supplied_default_and_upgrades_generated_variants() {
    let root = TestDir::new("gitignore-default");
    let path = root.join(".gitignore");
    assert!(ensure_gitignore(&path));
    assert_eq!(std::fs::read_to_string(&path).unwrap(), DEFAULT);
    for stale in [
        "# Ting data files\nccting.db\n",
        " \n# Ting data files custom header\n*.db\n",
        "\u{feff}# Ting data files\nccting.db\n",
        "# Ting data files\n\u{0085}*\n",
    ] {
        std::fs::write(&path, stale).unwrap();
        assert!(ensure_gitignore(&path));
        assert_eq!(std::fs::read_to_string(&path).unwrap(), DEFAULT);
    }
}

#[test]
fn preserves_user_text_and_generated_text_with_a_bare_wildcard() {
    let root = TestDir::new("gitignore-preserve");
    let path = root.join(".gitignore");
    for keep in [
        "",
        "# Mine\n*.db\n",
        "# Ting data files\r\n  *  \r\n!keep\r\n",
        "# Ting data files\n\u{feff}*\u{feff}\n!keep\n",
        "# CodeGraph data files\n*\n!keep\n",
        "# CodeGraph data files\nccting.db\n",
        " \n# CodeGraph data files\nccting.db\n",
        "\u{feff}# CodeGraph data files\nccting.db\n",
        DEFAULT,
    ] {
        std::fs::write(&path, keep).unwrap();
        assert!(ensure_gitignore(&path));
        assert_eq!(std::fs::read_to_string(&path).unwrap(), keep);
    }
}

#[test]
fn preserves_non_utf8_user_and_current_generated_ignores() {
    let root = TestDir::new("gitignore-non-utf8");
    let path = root.join(".gitignore");
    for keep in [
        b"# Mine\n\xff\n".as_slice(),
        b"# Ting data files\n*\n\xff\n".as_slice(),
    ] {
        std::fs::write(&path, keep).unwrap();
        assert!(ensure_gitignore(&path));
        assert_eq!(std::fs::read(&path).unwrap(), keep);
    }
}

#[test]
fn reports_a_needed_write_failure_without_throwing() {
    let root = TestDir::new("gitignore-failure");
    let path = root.join(".gitignore");
    std::fs::create_dir(&path).unwrap();
    assert!(!ensure_gitignore(&path));
}
