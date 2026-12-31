// codechi:test zut
use super::empty_if_missing::empty_if_missing;
use crate::FileSourceError;

#[test]
fn empty_if_missing_cases() {
    for (label, result, expected) in [
        ("not found", Err(FileSourceError::NotFound), Ok(Vec::<u8>::new())),
        ("ok passes", Ok(vec![1u8, 2]), Ok(vec![1, 2])),
        ("other error passes", Err(FileSourceError::Io("boom".to_string())), Err(FileSourceError::Io("boom".to_string()))),
    ] {
        assert_eq!(empty_if_missing(result), expected, "{label}");
    }
}
