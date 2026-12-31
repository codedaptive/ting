// codechi:test zut
//! `is_cpp_library_type`: a `std` type with a lowercase name (fork name-matcher.ts:18170-18220).

use super::is_cpp_library_type::is_cpp_library_type;

#[test]
fn zut_is_cpp_library_type_takes_lowercase_std_names() {
    let mut failures = Vec::new();
    for (written, expected) in [
        ("std::string", true),
        ("::std::vector", true),
        ("std::chrono::duration", true),
        ("std::Widget", false),
        ("std", false),
        ("string", false),
        ("argparse::Argument", false),
        ("absl::flat_hash_set", false),
        ("mystd::string", false),
        ("app::std::string", false),
        ("std::_Hidden", false),
    ] {
        let actual = is_cpp_library_type(written);
        if actual != expected {
            failures.push((written, expected, actual));
        }
    }
    assert!(failures.is_empty(), "failed rows (written, expected, actual): {failures:?}");
}
