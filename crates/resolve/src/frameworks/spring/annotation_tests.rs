// codechi:test zut
use super::read_annotation::read_annotation;
use ::shared::Language;

const WITH_ARGUMENTS: [(&str, usize, Language, &str); 2] = [
    ("π @Value(\"é→ü\") tail", 3, Language::Java, " tail"),
    ("λ @field:Named(\"東京\") val", 3, Language::Kotlin, " val"),
];

#[test]
fn zut_arguments_borrow_from_the_source_buffer() {
    for (source, at, lang, _) in WITH_ARGUMENTS {
        let annotation = read_annotation(source, at, lang).unwrap();
        let source_range = source.as_bytes().as_ptr_range();
        let args_range = annotation.args.as_bytes().as_ptr_range();
        assert!(source_range.contains(&args_range.start));
        assert!(args_range.end <= source_range.end);
    }
}

#[test]
fn zut_arguments_are_exactly_the_text_between_parentheses() {
    for (source, at, lang, _) in WITH_ARGUMENTS {
        let annotation = read_annotation(source, at, lang).unwrap();
        assert!(!annotation.args.is_empty());
        assert!(source[..annotation.end].ends_with(&format!("({})", annotation.args)));
    }
}

#[test]
fn zut_end_is_the_byte_offset_after_the_annotation() {
    for (source, at, lang, rest) in WITH_ARGUMENTS {
        let annotation = read_annotation(source, at, lang).unwrap();
        assert!(source.is_char_boundary(annotation.end));
        assert_eq!(&source[annotation.end..], rest);
    }
}

#[test]
fn zut_bare_annotations_have_empty_arguments() {
    for (source, at, lang) in [
        ("π @Primary 名", 3, Language::Java),
        ("λ @field:Inject 値", 3, Language::Kotlin),
    ] {
        let annotation = read_annotation(source, at, lang).unwrap();
        assert_eq!(annotation.args, "");
    }
}
