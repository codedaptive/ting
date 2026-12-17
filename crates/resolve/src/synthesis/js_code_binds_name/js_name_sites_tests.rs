// codechi:test zit
use super::js_name_sites::js_name_sites;
use super::js_name_sites_type::JsNameSites;

// 4fdda779 name-matcher.ts:13743-13775: a declaration's name has a blank (or a char past ASCII) before it; a
// parameter's has `(`, `,`, `.`, a blank, past ASCII or the start before it and `?`, `:`, `=`, `,` or `)` after it.

fn sites(declaration: bool, parameter: bool) -> JsNameSites {
    JsNameSites {
        declaration,
        parameter,
    }
}

#[test]
fn name_that_is_no_binding_name_keeps_both() {
    // JS_BINDING_NAME, name-matcher.ts:14019 and :13762.
    assert_eq!(js_name_sites("anything", "a.b"), sites(true, true));
}

#[test]
fn member_call_is_neither() {
    assert_eq!(js_name_sites("x.Card()", "Card"), sites(false, false));
}

#[test]
fn blank_before_and_equals_after_is_both() {
    assert_eq!(js_name_sites(" Card = 1", "Card"), sites(true, true));
}

#[test]
fn paren_before_and_after_is_a_parameter_only() {
    assert_eq!(js_name_sites("(Card)", "Card"), sites(false, true));
}

#[test]
fn nothing_after_the_name_is_no_parameter() {
    assert_eq!(js_name_sites("const Card", "Card"), sites(true, false));
}

#[test]
fn char_past_ascii_before_counts_for_both() {
    assert_eq!(js_name_sites("\u{e9}Card,", "Card"), sites(true, true));
}
