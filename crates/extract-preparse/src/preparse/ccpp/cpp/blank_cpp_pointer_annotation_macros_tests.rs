// codechi:test zut
use super::blank_cpp_pointer_annotation_macros;

fn run(s: &str) -> String {
    String::from_utf16_lossy(&blank_cpp_pointer_annotation_macros(&s.encode_utf16().collect::<Vec<u16>>()))
}

fn blank_words(src: &str, words: &[&str]) -> String {
    words.iter().fold(src.to_string(), |s, w| s.replacen(w, &" ".repeat(w.len()), 1))
}

#[test]
fn blanks_annotations_between_pointer_and_name() {
    let one = "const Descriptor* PROTOBUF_NONNULL descriptor();";
    assert_eq!(run(one), blank_words(one, &["PROTOBUF_NONNULL"]));
    let two = "void Swap(Any* PROTOBUF_RESTRICT PROTOBUF_NONNULL other);";
    assert_eq!(run(two), blank_words(two, &["PROTOBUF_RESTRICT", "PROTOBUF_NONNULL"]));
    let star = "const F* PROTOBUF_NULLABLE* PROTOBUF_NONNULL field;";
    assert_eq!(run(star), blank_words(star, &["PROTOBUF_NULLABLE", "PROTOBUF_NONNULL"]));
    let reference = "Foo& REF_ANNOT x = y;";
    assert_eq!(run(reference), blank_words(reference, &["REF_ANNOT"]));
}

#[test]
fn leaves_products_bit_tests_and_trailing_names() {
    for src in [
        "n = sizeof(int) * CHAR_BIT * 3;",
        "x = a * MAX_LEN + 1;",
        "if (flags & FOO_BIT) {}",
        "f(Foo* PROTOBUF_NONNULL)",
        "y = 2 * FOO_X y;",
        "a * FOO_X and b",
        "flags & FOO_BIT\n  * ok",
    ] {
        assert_eq!(run(src), src);
    }
}
