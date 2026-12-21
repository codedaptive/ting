// codechi:test zut
use super::disk_content_hash::disk_content_hash;
use crate::temp_dir;
use ::source_files::{stat_of, MPEG_TS_SNIFF_BYTES};

#[test]
fn distinguishes_hash_skipped_missing_and_unreadable() {
    let root = temp_dir("disk-content");
    std::fs::write(root.join("a.rs"), "abc").unwrap();
    let mut video = vec![0; MPEG_TS_SNIFF_BYTES];
    for packet in video.chunks_mut(188) {
        packet[0] = 0x47;
    }
    std::fs::write(root.join("clip.ts"), video).unwrap();
    std::fs::create_dir(root.join("dir.rs")).unwrap();
    let abc = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
    for (path, expected) in [
        ("a.rs", Ok(Some(Some(abc)))),
        ("clip.ts", Ok(Some(None))),
        ("missing.rs", Ok(None)),
        ("dir.rs", Err(())),
    ] {
        let result = disk_content_hash(&root, path);
        assert_eq!(result.as_ref().map(|v| v.as_ref().map(|c| c.hash.as_deref())).map_err(|_| ()), expected, "{path}");
    }
    let metadata = std::fs::metadata(root.join("a.rs")).unwrap();
    let content = disk_content_hash(&root, "a.rs").unwrap().unwrap();
    assert_eq!(content.stat, stat_of(&metadata, 3));
    assert!(content.stat.modified_at > 0);
}
