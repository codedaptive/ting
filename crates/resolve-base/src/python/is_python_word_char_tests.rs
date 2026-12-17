// codechi:test zut
use super::is_python_word_char;

#[test]
fn zut_ascii_letters_digits_and_underscore_are_word_chars() {
    for c in ['a', 'z', 'A', 'Z', '0', '9', '_'] {
        assert!(is_python_word_char(c), "{c:?}");
    }
}

#[test]
fn zut_punctuation_space_and_non_ascii_are_not_word_chars() {
    // Decoys: `.` joins dotted names but is no word character; `é`, `π` and the Arabic-Indic digit are letters and
    // digits Python accepts that JavaScript's ASCII `\w` rejects.
    for c in ['.', '$', '-', ' ', '\t', '(', '[', 'é', 'π', '\u{663}'] {
        assert!(!is_python_word_char(c), "{c:?}");
    }
}
