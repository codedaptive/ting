use std::path::Path;
use tool_support_folder::is_partial_folder;
#[test]
fn sparse_checkout_rejects_bad_tree_states() {
    let root = Path::new("/sparse");
    let mut sources = source_memory::MemorySource::default();
    let folder = root.join(".jj/working_copy");
    // Fields the walk must skip before field 3: 2 (length-delimited), 1 (fixed64), 4 (fixed32), 5 (varint 150).
    let skipped: &[u8] =
        &[0x12, 0x02, 0xaa, 0xbb, 0x09, 1, 2, 3, 4, 5, 6, 7, 8, 0x25, 1, 2, 3, 4, 0x28, 0x96, 0x01];
    // Field 3 holding field 1 "inside" and field 1 "src": 2 + 6 + 2 + 3 = 13 bytes.
    let sparse: &[u8] =
        &[0x1a, 0x0d, 0x0a, 0x06, b'i', b'n', b's', b'i', b'd', b'e', 0x0a, 0x03, b's', b'r', b'c'];
    let rows: [(&str, Vec<u8>, Option<Vec<&str>>); 6] = [
        ("sparse list", [skipped, sparse].concat(), Some(vec!["inside", "src"])),
        ("full workspace", vec![0x1a, 0x02, 0x0a, 0x00], Some(vec![""])),
        ("no field 3", skipped.to_vec(), None),
        ("garbage", vec![0xff, 0xff], None),
        ("truncated field 3", vec![0x1a, 0x0d, 0x0a, 0x06, b'i', b'n'], None),
        ("group wire type", [sparse, &[0x0b]].concat(), None),
    ];
    for (name, bytes, expected) in rows {
        sources.insert(folder.join("tree_state"), bytes, 1);
        let partial = expected.is_some_and(|prefixes| !prefixes.contains(&""));
        assert_eq!(is_partial_folder(&vcs_fake::Repository::default(), &sources, root), partial, "{name}");
    }
}
