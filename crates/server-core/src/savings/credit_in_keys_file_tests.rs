// codechi:test rit
use super::credit_in_keys_file;
use shared::test_support::TempDir;
use std::fs;
use std::time::{Duration, SystemTime};

#[test]
fn credits_ranked_pairs_once_and_prunes_only_on_new_keys() {
    let tmp = TempDir::new("keys");
    let dir = tmp.join("sessions");
    let pair = ("b c".to_owned(), "1".to_owned());
    let files = [pair.clone(), ("a".into(), "1".into()), pair];
    assert_eq!(credit_in_keys_file(&tmp.path, "s", &files), ["b c", "a"]);
    for name in ["old.keys", "old.txt"] {
        fs::File::create(dir.join(name)).unwrap().set_modified(SystemTime::now() - Duration::from_secs(31 * 86400)).unwrap();
    }
    assert!(credit_in_keys_file(&tmp.path, "s", &files).is_empty());
    assert!(dir.join("old.keys").exists());
    assert_eq!(credit_in_keys_file(&tmp.path, "s", &[("a".into(), "2".into())]), ["a"]);
    let keys = dir.join("s.keys");
    assert_eq!(fs::read_to_string(&keys).unwrap(), "1 b c\n1 a\n2 a\n");
    assert_eq!(credit_in_keys_file(&tmp.path, "next", &files), ["b c", "a"]);
    assert!(!dir.join("old.keys").exists());
    assert!(dir.join("old.txt").exists());
    assert!(keys.exists());
    fs::write(&keys, [255]).unwrap();
    assert_eq!(credit_in_keys_file(&tmp.path, "s", &files), ["b c", "a", "b c"]);
    assert_eq!(fs::read(&keys).unwrap(), [255]);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        for (path, mode) in [(&dir, 0o700), (&keys, 0o600)] {
            assert_eq!(fs::metadata(path).unwrap().permissions().mode() & 0o777, mode, "{path:?}");
        }
        fs::write(&keys, "1 a\n").unwrap();
        std::os::unix::fs::symlink(&keys, dir.join("link.keys")).unwrap();
        credit_in_keys_file(&tmp.path, "link", &files);
        assert_eq!(fs::read_to_string(keys).unwrap(), "1 a\n");
    }
}

#[test]
fn credits_a_file_once_across_concurrent_calls() {
    let tmp = TempDir::new("keys-race");
    let gate = std::sync::Barrier::new(8);
    let files = [("a".to_owned(), "1".to_owned())];
    let credited: usize = std::thread::scope(|scope| {
        let calls: Vec<_> = (0..8)
            .map(|_| scope.spawn(|| {
                gate.wait();
                credit_in_keys_file(&tmp.path, "s", &files).len()
            }))
            .collect();
        calls.into_iter().map(|call| call.join().unwrap()).sum()
    });
    assert_eq!(credited, 1);
    assert_eq!(fs::read_to_string(tmp.join("sessions").join("s.keys")).unwrap(), "1 a\n");
}
