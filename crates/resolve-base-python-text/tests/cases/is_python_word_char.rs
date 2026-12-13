use resolve_base_python_text::is_python_word_char;

#[test]
fn only_ascii_word_characters_match() {
    for c in ['a', 'z', 'A', 'Z', '0', '9', '_'] {
        assert!(is_python_word_char(c), "{c:?}");
    }
    // Decoys: `.` joins dotted names but is no word character; `é`, `π` and the Arabic-Indic digit are letters and
    // digits Python accepts that JavaScript's ASCII `\w` rejects.
    for c in ['.', '$', '-', ' ', '\t', '(', '[', 'é', 'π', '\u{663}'] {
        assert!(!is_python_word_char(c), "{c:?}");
    }
}
