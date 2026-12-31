// codechi:test zit
use super::{js_regex, js_replace_all};

fn units(s: &str) -> Vec<u16> {
    s.encode_utf16().collect()
}

#[test]
fn replaces_every_match_with_what_the_closure_makes() {
    let re = js_regex(r"\s*##\s*", "").unwrap();
    assert_eq!(String::from_utf16_lossy(&js_replace_all(&units("a ## b##c"), &re, |_| Vec::new())), "abc");
    let words = js_regex(r"[A-Za-z_]\w*", "").unwrap();
    let out = js_replace_all(&units("X + y"), &words, |w| if w == units("X") { units("int") } else { w.to_vec() });
    assert_eq!(String::from_utf16_lossy(&out), "int + y");
}

#[test]
fn keeps_non_ascii_units_and_reads_their_spaces() {
    let re = js_regex(r"\s+", "").unwrap();
    assert_eq!(String::from_utf16_lossy(&js_replace_all(&units("é\u{a0} 😀"), &re, |_| units("_"))), "é_😀");
}
