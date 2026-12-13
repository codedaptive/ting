use resolve_base_disk::sorted_utf8_names;
use std::ffi::OsString;

#[test]
fn native_names_are_sorted_and_invalid_text_is_omitted() {
    let names = ["src", "b", "a", "lib", "B"].map(OsString::from);
    #[cfg(unix)]
    let names = {
        use std::os::unix::ffi::OsStringExt;
        names.into_iter().chain([OsString::from_vec(vec![0xff])])
    };
    #[cfg(windows)]
    let names = {
        use std::os::windows::ffi::OsStringExt;
        names.into_iter().chain([OsString::from_wide(&[0xd800])])
    };
    assert_eq!(sorted_utf8_names(names), ["B", "a", "b", "lib", "src"]);
    assert!(sorted_utf8_names([]).is_empty());
}
