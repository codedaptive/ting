// codechi:test zut
use super::partial_index_sign::PARTIAL_INDEX_SIGN;

#[test]
fn partial_folder_sign_text() {
    assert_eq!(PARTIAL_INDEX_SIGN, "> **Partial index:** this folder holds only part of the repository, and its index covers only the folder's paths. Anything outside the folder (callers, dependents, tests, files) is missing from this answer.");
}
