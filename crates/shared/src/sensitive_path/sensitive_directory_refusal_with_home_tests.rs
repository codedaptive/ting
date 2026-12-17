// codechi:test zit
//! Sensitive-directory refusal with an isolated home (fork security.test.ts:419-570).

use std::fs;
#[cfg(unix)]
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

use super::native_real_path::native_real_path;
use super::sensitive_directory_refusal_with_home as refusal;
use crate::test_support::TempDir;

struct Fixture {
    // Keeps the temp dir alive; the link tests read it.
    #[cfg_attr(not(any(unix, windows)), allow(dead_code))]
    dir: TempDir,
    home: PathBuf,
    links: Vec<PathBuf>,
}

impl Fixture {
    fn new(name: &str) -> Self {
        let dir = TempDir::new(name);
        // The plain spelling, as the fork's temp dir has; on unix TempDir's path already is.
        let home = native_real_path(&dir.path).expect("temp dir resolves").join("home");
        fs::create_dir_all(home.join(".ssh")).unwrap();
        fs::create_dir_all(home.join(".config/nvim")).unwrap();
        Self { dir, home, links: Vec::new() }
    }

    #[cfg(unix)]
    fn link(&mut self, target: &Path, name: &str) -> PathBuf {
        let link = self.dir.join(name);
        symlink(target, &link).unwrap();
        self.links.push(link.clone());
        link
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        for link in self.links.iter().rev() {
            // A Windows directory link is removed as a directory; a unix link as a file.
            #[cfg(windows)]
            fs::remove_dir(link).unwrap();
            #[cfg(not(windows))]
            fs::remove_file(link).unwrap();
        }
    }
}

fn home_message(path: &Path) -> Option<String> {
    Some(format!("Refusing to operate on sensitive directory: {}", path.display()))
}

#[cfg(unix)]
fn resolved_message(path: &Path, target: &Path, system: bool) -> Option<String> {
    let kind = if system { "sensitive system directory" } else { "sensitive directory" };
    Some(format!("Refusing to operate on {kind}: {} (resolves to {})", path.display(), target.display()))
}

// fork security.test.ts:422-425; utils.ts:378-388.
#[cfg(unix)]
#[test]
fn system_exact_paths_are_refused() {
    for path in ["/", "/etc", "/ETC"] {
        assert_eq!(refusal(Path::new(path), None), Some(format!("Refusing to operate on sensitive system directory: {path}")));
    }
}

// fork security.test.ts:422-425; utils.ts:285-303.
#[cfg(target_os = "macos")]
#[test]
fn macos_system_real_path_is_refused() {
    assert_eq!(refusal(Path::new("/private/etc"), None), Some("Refusing to operate on sensitive system directory: /private/etc".into()));
}

// fork security.test.ts:503-520; utils.ts:369-388.
#[cfg(unix)]
#[test]
fn symlink_to_system_directory_names_its_real_target() {
    let mut f = Fixture::new("sensitive-system-link");
    let link = f.link(Path::new("/etc"), "etc-link");
    assert_eq!(refusal(&link, Some(&f.home)), resolved_message(&link, &fs::canonicalize("/etc").unwrap(), true));
}

// fork security.test.ts:508-517.
#[cfg(unix)]
#[test]
fn symlink_to_ssh_names_its_real_target() {
    let mut f = Fixture::new("sensitive-ssh-link");
    let ssh = f.home.join(".ssh");
    let link = f.link(&ssh, "ssh-link");
    assert_eq!(refusal(&link, Some(&f.home)), resolved_message(&link, &ssh, false));
}

// fork security.test.ts:508-515.
#[cfg(unix)]
#[test]
fn symlink_to_config_and_its_child_are_refused() {
    let mut f = Fixture::new("sensitive-config-link");
    let config = f.home.join(".config");
    let link = f.link(&config, "config-link");
    assert_eq!(refusal(&link, Some(&f.home)), resolved_message(&link, &config, false));
    assert_eq!(refusal(&link.join("nvim"), Some(&f.home)), resolved_message(&link.join("nvim"), &config.join("nvim"), false));
}

// fork security.test.ts:518-520.
#[cfg(unix)]
#[test]
fn symlink_to_ordinary_directory_is_allowed() {
    let mut f = Fixture::new("sensitive-ordinary-link");
    let project = f.dir.join("project");
    fs::create_dir(&project).unwrap();
    let link = f.link(&project, "project-link");
    assert_eq!(refusal(&link, Some(&f.home)), None);
}

// fork security.test.ts:523-532.
#[cfg(unix)]
#[test]
fn linked_ssh_refuses_its_real_target_and_another_link() {
    let mut f = Fixture::new("sensitive-dotfiles");
    let ssh = f.home.join(".ssh");
    let dotfiles = f.dir.join("dotfiles");
    fs::create_dir(&dotfiles).unwrap();
    fs::remove_dir(&ssh).unwrap();
    symlink(&dotfiles, &ssh).unwrap();
    f.links.push(ssh.clone());
    let link = f.link(&ssh, "other-ssh");
    assert_eq!(refusal(&dotfiles, Some(&f.home)), home_message(&dotfiles));
    assert_eq!(refusal(&link, Some(&f.home)), resolved_message(&link, &dotfiles, false));
}

// fork security.test.ts:535-543.
#[cfg(unix)]
#[test]
fn linked_home_refuses_both_real_and_linked_spellings() {
    let mut f = Fixture::new("sensitive-linked-home");
    let real = f.dir.join("real-home");
    fs::create_dir_all(real.join(".aws")).unwrap();
    let linked = f.link(&real, "linked-home");
    assert_eq!(refusal(&real.join(".aws"), Some(&linked)), home_message(&real.join(".aws")));
    assert_eq!(refusal(&linked.join(".aws"), Some(&linked)), home_message(&linked.join(".aws")));
}

// fork security.test.ts:508-515; utils.ts:363-367.
#[test]
fn missing_descendant_of_ssh_is_refused_without_stat() {
    let f = Fixture::new("sensitive-missing");
    let path = f.home.join(".ssh").join("missing");
    assert_eq!(refusal(&path, Some(&f.home)), home_message(&path));
}

// fork security.test.ts:545-553.
#[cfg(any(target_os = "macos", target_os = "windows"))]
#[test]
fn case_variants_of_sensitive_home_trees_are_refused() {
    let f = Fixture::new("sensitive-case");
    let upper_home = PathBuf::from(f.home.to_string_lossy().to_uppercase());
    for path in [f.home.join(".SSH"), f.home.join(".Config").join("nvim"), upper_home.join(".config")] {
        assert_eq!(refusal(&path, Some(&f.home)), home_message(&path));
    }
}

// fork security.test.ts:470-489, 508-517; utils.ts:310-325.
#[test]
fn home_cache_is_keyed_by_home() {
    let a = Fixture::new("sensitive-cache-a");
    let b = Fixture::new("sensitive-cache-b");
    assert_eq!(refusal(&a.home.join(".ssh"), Some(&a.home)), home_message(&a.home.join(".ssh")));
    assert_eq!(refusal(&b.home.join(".ssh"), Some(&b.home)), home_message(&b.home.join(".ssh")));
}

// The `\\?\` strip keeps a lone surrogate, so realpath follows the link (a lossy strip names no file).
#[cfg(windows)]
#[test]
fn prefixed_link_under_a_surrogate_named_folder_is_refused() {
    use std::ffi::OsString;
    use std::os::windows::ffi::OsStringExt;
    let mut f = Fixture::new("sensitive-wide");
    let name = [vec![u16::from(b'a'), 0xD800], "b".encode_utf16().collect()].concat();
    let folder = f.dir.path.join(OsString::from_wide(&name));
    fs::create_dir(&folder).unwrap();
    let link = folder.join("link");
    std::os::windows::fs::symlink_dir(f.home.join(".ssh"), &link).unwrap();
    f.links.push(link.clone());
    // TempDir's path is the `\\?\` spelling on Windows, so `link` is the prefixed form.
    let got = refusal(&link, Some(&f.home));
    assert!(got.is_some_and(|m| m.starts_with("Refusing to operate on sensitive directory: ")));
}
