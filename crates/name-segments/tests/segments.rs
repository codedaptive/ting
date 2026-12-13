use name_segments::split_identifier_segments as split;

#[test]
fn unicode_humps_acronyms_and_digits_stay_with_the_right_word() {
    assert_eq!(split("größeÄnderung.parseHTMLDocument"), ["größe", "änderung", "parse", "html", "document"]);
    assert_eq!(split("HTMLParser_base64Encode-parseHTML5Doc"), ["html", "parser", "base64", "encode", "parse", "html5", "doc"]);
}

#[test]
fn first_occurrence_wins_after_lowercasing_and_filtering_numbers() {
    assert!(split("").is_empty());
    assert_eq!(split("UserId.x_42-１２-user_ID.getData"), ["user", "id", "get", "data"]);
}

#[test]
fn length_limits_count_utf16_units() {
    let word = "𐐨".repeat(16);
    assert_eq!(split(&format!("x.𐐨.{word}.{word}a")), ["𐐨", word.as_str()]);
    assert_eq!(split(&"a".repeat(32)), ["a".repeat(32)]);
    assert!(split(&"a".repeat(33)).is_empty());
}

#[test]
fn the_first_twelve_distinct_words_survive() {
    let words: Vec<_> = (0..14).map(|i| format!("word{i}")).collect();
    assert_eq!(split(&format!("x.word0.{}", words.join("."))), words[..12]);
}
