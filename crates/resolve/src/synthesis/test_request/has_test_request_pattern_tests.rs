// codechi:test zut
//! `has_test_request_pattern` (4fdda779 tier-synthesizer.ts:940-944).

use super::has_test_request_pattern;

#[test]
fn zut_has_test_request_pattern_needs_a_test_file_naming_a_client() {
    const JAVA_TEST: &str = "src/test/java/demo/OwnerTests.java";
    for (path, content, expected) in [
        (JAVA_TEST, "mockMvc.perform(get(\"/x\"));", true),
        (JAVA_TEST, "WebTestClient client;", true),
        (JAVA_TEST, "TestRestTemplate template;", true),
        (JAVA_TEST, "RestAssured.get(\"/x\");", true),
        (JAVA_TEST, "given().when ( ).get(\"/x\");", true),
        (JAVA_TEST, "MyRestTemplates x; WebTestClients y;", false),
        (JAVA_TEST, "class OwnerTests {}", false),
        ("tests/Feature/HomeTest.php", "$this ->get('/');", true),
        (
            "tests/Feature/HomeTest.php",
            "use function Pest\\Laravel\\get;",
            true,
        ),
        (
            "src/main/java/demo/Owner.java",
            "mockMvc.perform(get(\"/x\"));",
            false,
        ),
        (
            "src/test/ts/owner.test.ts",
            "mockMvc.perform(get(\"/x\"));",
            false,
        ),
    ] {
        assert_eq!(
            has_test_request_pattern(path, content),
            expected,
            "{path} {content}"
        );
    }
}
