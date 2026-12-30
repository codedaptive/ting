// codechi:test zit
use std::fs;

use crate::test_dir::TestDir;

use super::copy_dir::copy_dir;

#[test]
fn zit_copy_dir_creates_the_target_and_copies_every_file() {
    let rows: [(&str, &[(&str, &[u8])]); 2] = [
        (
            "two-files",
            &[("a.sh", b"echo a\n"), ("b.bin", b"\x00\xff\x7f")],
        ),
        ("empty", &[]),
    ];
    for (label, files) in rows {
        let root = TestDir::new(&format!("copy-dir-{label}"));
        let source = root.path.join("source");
        let target = root.path.join("missing/target");
        fs::create_dir(&source).unwrap();
        for (name, bytes) in files {
            fs::write(source.join(name), bytes).unwrap();
        }

        copy_dir(&source, &target);

        assert!(target.is_dir(), "{label}: missing target");
        assert_eq!(
            fs::read_dir(&target).unwrap().count(),
            files.len(),
            "{label}: entry count"
        );
        for (name, bytes) in files {
            assert_eq!(
                fs::read(target.join(name)).unwrap(),
                *bytes,
                "{label}: {name}"
            );
        }
    }
}
