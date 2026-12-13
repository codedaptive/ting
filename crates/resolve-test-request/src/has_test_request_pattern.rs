//! `has_test_request_pattern`: whether a file can hold a test request (fork 4fdda779, tier-synthesizer.ts:940-944).

use std::sync::OnceLock;

use regex::Regex;

use crate::is_test_request_file::is_test_request_file;

/// Whether `file_path` is a Java, Kotlin or PHP test file whose `content` names a request client: MockMvc,
/// WebTestClient, a RestTemplate, RestAssured, `.when()`, `$this->` or Pest's Laravel helpers (4fdda779 :940-944).
pub fn has_test_request_pattern(file_path: &str, content: &str) -> bool {
    is_test_request_file(file_path) && request_client().is_match(content)
}

/// The fork's TEST_REQUEST_GATE with JavaScript's ASCII `\b` (4fdda779 :940).
fn request_client() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(concat!(
            r"[mM]ockMvc|[wW]ebTestClient(?-u:\b)|[rR]estTemplate(?-u:\b)|(?-u:\b)RestAssured(?-u:\b)",
            r"|\.\s*when\s*\(\s*\)|\$this\s*->|Pest\\Laravel",
        ))
        .expect("literal regex")
    })
}
