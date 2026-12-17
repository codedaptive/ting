use crate::{is_generated_file, is_test_file};

/// Exclude tests, examples and generated files from dominant-file ranking.
pub fn useful_file(path: &str, generated: bool) -> bool {
    !generated
        && !is_test_file(path)
        && !path.rsplit('/').skip(1).any(|dir| dir.eq_ignore_ascii_case("__test__"))
        && !is_generated_file(path)
}
