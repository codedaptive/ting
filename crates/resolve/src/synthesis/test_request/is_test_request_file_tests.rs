// codechi:test zut
//! `is_test_request_file` (4fdda779 tier-synthesizer.ts:920, 943).

use super::is_test_request_file;

#[test]
fn zut_is_test_request_file_needs_the_extension_and_a_test_path() {
    for (path, expected) in [
        ("src/test/java/demo/OwnerTests.java", true),
        ("src/test/kotlin/demo/ApiTest.kt", true),
        ("tests/build.gradle.kts", true),
        ("tests/Feature/HomeTest.php", true),
        ("src/main/java/demo/Owner.java", false),
        ("app/Http/Home.php", false),
        ("tests/home.test.ts", false),
        ("src/test/java/demo/OwnerTests.JAVA", false),
    ] {
        assert_eq!(is_test_request_file(path), expected, "{path}");
    }
}
