use super::TEST_PATH;

pub fn is_blast_test_path(path: &str) -> bool {
    ::shared::is_declared_test(path) || TEST_PATH.is_match(path)
}
