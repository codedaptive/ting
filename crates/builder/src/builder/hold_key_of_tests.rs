// codechi:test rit
//! Tests of `HoldKey::of`: a real temp root, since the key names its canonical path.

use super::hold_key::HoldKey;
use ::repo_state::git::temp_dir;

#[test]
fn hold_key_of_is_one_key_per_root_and_folder() {
    let dir = temp_dir("hold-key");
    let real = dir.join("real");
    std::fs::create_dir_all(real.join("sub")).unwrap();
    let other = real.join("sub").join("..");
    // (left root, left folder, right root, right folder, the same key)
    let rows = [
        (&real, Some("cg-alt"), &other, Some("cg-alt"), true),
        (&real, Some("cg-alt"), &real, Some(" cg-alt "), true),
        (&real, Some("cg-alt"), &real, Some("cg-other"), false),
        (&real, Some("cg-alt"), &real, None, false),
        (&real, Some(""), &other, None, true),
        (&real, Some("  "), &real, None, true),
    ];
    for (left, left_folder, right, right_folder, same) in rows {
        let (a, b) = (HoldKey::of(left, left_folder), HoldKey::of(right, right_folder));
        assert_eq!(a == b, same, "{a:?} vs {b:?}");
    }
    assert_eq!(
        HoldKey::of(&other, Some("cg-alt")),
        HoldKey { root: real.to_string_lossy().into_owned(), folder: Some("cg-alt".into()) }
    );
}
