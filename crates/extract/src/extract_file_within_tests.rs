// codechi:test rit
use super::extract_file_within;
use ::extract_base::KernelError;
use ::shared::Language;

#[test]
fn a_language_outside_the_kernel_is_refused_before_any_budget() {
    assert_eq!(
        extract_file_within("a.x", "x", Language::Unknown, 0),
        Err(KernelError::Unsupported(Language::Unknown))
    );
}
