use super::create_owner_only_dir_all;
#[cfg(windows)]
use super::{current_user_sid, path_owner_and_dacl};
use crate::test_repo::TempDir;

mod integration {
    use super::*;

    #[cfg(unix)]
    #[test]
    fn zit_created_folders_are_mode_0700_under_umask_022_and_000_and_an_existing_one_keeps_its_mode() {
        use std::os::unix::fs::PermissionsExt;

        if let Some(mask) = std::env::var_os("TESSERA_OWNER_ONLY_TEST_UMASK") {
            let mask = u32::from_str_radix(mask.to_str().unwrap(), 8).unwrap();
            // SAFETY: Only this child process changes its umask.
            unsafe { libc::umask(mask as libc::mode_t) };
            let path = std::path::PathBuf::from(std::env::var_os("TESSERA_OWNER_ONLY_TEST_PATH").unwrap());
            create_owner_only_dir_all(&path).unwrap();
            create_owner_only_dir_all(&path).unwrap();
            return;
        }

        let test = format!(
            "{}::zit_created_folders_are_mode_0700_under_umask_022_and_000_and_an_existing_one_keeps_its_mode",
            module_path!().split_once("::").unwrap().1
        );
        for mask in [0o022, 0o000] {
            let tmp = TempDir::new("owner-only-dirs");
            let existing = tmp.join("a");
            std::fs::create_dir(&existing).unwrap();
            std::fs::set_permissions(&existing, std::fs::Permissions::from_mode(0o755)).unwrap();
            let output = std::process::Command::new(std::env::current_exe().unwrap())
                .args(["--exact", &test, "--nocapture", "--test-threads=1"])
                .env("TESSERA_OWNER_ONLY_TEST_UMASK", format!("{mask:o}"))
                .env("TESSERA_OWNER_ONLY_TEST_PATH", tmp.join("a/b/c"))
                .output()
                .unwrap();
            let stdout = String::from_utf8_lossy(&output.stdout);
            assert!(output.status.success(), "umask {mask:03o}: {stdout}\n{}", String::from_utf8_lossy(&output.stderr));
            assert!(stdout.contains("1 passed; 0 failed"), "umask {mask:03o}: {stdout}");
            for (dir, expected) in [("a", 0o755), ("a/b", 0o700), ("a/b/c", 0o700)] {
                let mode = std::fs::metadata(tmp.join(dir)).unwrap().permissions().mode() & 0o777;
                assert_eq!(mode, expected, "umask {mask:03o}: {dir}");
            }
        }
    }

    #[cfg(windows)]
    #[test]
    fn zit_missing_folders_are_owner_only_for_their_contents_and_an_existing_one_keeps_its_acl() {
        let tmp = TempDir::new("owner-only-dirs");
        let existing = tmp.join("a");
        std::fs::create_dir(&existing).unwrap();
        let (_, existing_dacl) = path_owner_and_dacl(&existing);
        let sid = current_user_sid().unwrap();
        let leaf = tmp.join("a/b/c");
        create_owner_only_dir_all(&leaf).unwrap();
        let expected = [
            format!("D:P(A;OICI;GA;;;{sid})"),
            format!("D:P(A;OICI;FA;;;{sid})"),
            format!("D:P(A;;FA;;;{sid})(A;OICIIO;GA;;;{sid})"),
        ];
        for (case, dir) in [("a/b", tmp.join("a/b")), ("a/b/c", leaf.clone())] {
            let (owned_by_user, dacl) = path_owner_and_dacl(&dir);
            assert!(owned_by_user, "{case}: the owner is not the current user, {sid}");
            assert!(expected.contains(&dacl), "{case}: {dacl}");
        }
        assert_eq!(path_owner_and_dacl(&existing).1, existing_dacl, "a's ACL");
        create_owner_only_dir_all(&leaf).unwrap();
    }
}
