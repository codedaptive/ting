use super::*;

#[test]
fn rit_markdown_composes_formatter_and_call_paths_with_final_newline() {
    let dir = indexed_source("context-composition", concat!(
        "export function parseToken(t: string){ return parseTokenExpiry(t) + t.trim().length; }\n",
        "export function parseTokenExpiry(t: string){ return parseExpiryValue(t); }\n",
        "export function parseExpiryValue(t: string){ return Date.parse(t); }\n",
    ));
    let (code, text, err) = run(&["parseToken", "parseTokenExpiry", "parseExpiryValue"], &dir);
    assert_eq!((code, err.as_str()), (0, ""));
    assert!(text.contains("## Call paths"), "{text}");
    assert!(text.contains("parseTokenExpiry") && text.contains("parseExpiryValue"), "{text}");
    assert!(text.ends_with("\n\nIndex: no revision write 1\n"), "{text}");
}

#[test]
fn rit_markdown_includes_low_confidence_note_when_retrieval_is_weak() {
    let dir = indexed("context-low-confidence");
    let (code, text, err) = run(&["expiry", "banana"], &dir);
    assert_eq!((code, err.as_str()), (0, ""));
    assert!(text.contains("This query matched mostly on common words"), "{text}");
    assert!(text.ends_with("\n\nIndex: no revision write 1\n"), "{text}");
}
