// codechi:test zut
use super::read_annotation::read_annotation;
use ::shared::Language;

fn read(s: &str, lang: Language) -> Option<(String, usize)> {
    read_annotation(s, 0, lang).map(|a| (a.args.to_string(), a.end))
}

// Fork java.ts:626-661: the arguments are a balanced group; `end` is past the closing `)`.
#[test]
fn zut_arguments_and_end_of_names_with_parentheses() {
    assert_eq!(read("@GetMapping(\"/x\") public", Language::Java), Some(("\"/x\"".to_string(), 17)));
    assert_eq!(read("@a.b.Name(x)", Language::Java), Some(("x".to_string(), 12)));
    assert_eq!(read("@Op(summary = \"a)b\")\nint f()", Language::Java), Some(("summary = \"a)b\"".to_string(), 20)));
    assert_eq!(read("@Op (k = (1))", Language::Java), Some(("k = (1)".to_string(), 13)));
}

// Fork java.ts:657-658: a bare name ends past the whitespace after it.
#[test]
fn zut_bare_annotation_ends_past_following_whitespace() {
    assert_eq!(read("@GetMapping  \n public", Language::Java), Some((String::new(), 15)));
    assert_eq!(read("@GetMapping", Language::Java), Some((String::new(), 11)));
}

// Fork java.ts:636-656: Kotlin's `@[A B]` group and `@field:Name` use-site target; Java reads neither.
#[test]
fn zut_kotlin_group_and_use_site_target() {
    assert_eq!(read("@[A B] fun f()", Language::Kotlin), Some((String::new(), 6)));
    assert_eq!(read("@field:JsonProperty(\"n\") val", Language::Kotlin), Some(("\"n\"".to_string(), 24)));
    assert_eq!(read("@field:JsonProperty(\"n\")", Language::Java), Some((String::new(), 6)));
    assert_eq!(read("@[A B]", Language::Java), None);
}

// Fork java.ts:634,651,659-660: no `@`, no name after it, or arguments that never close.
#[test]
fn zut_no_annotation_reads_none() {
    assert_eq!(read("GetMapping()", Language::Java), None);
    assert_eq!(read("@ Get()", Language::Java), None);
    assert_eq!(read("@Get(\"x\"", Language::Java), None);
    assert!(read_annotation("x @Get", 1, Language::Java).is_none());
    assert_eq!(read_annotation("x @Get(1)", 2, Language::Java).map(|a| a.end), Some(9));
}
