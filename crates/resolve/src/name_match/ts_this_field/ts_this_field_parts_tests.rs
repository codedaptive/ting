// codechi:test zut
use super::ts_this_field_parts;
use ::shared::Language;

// Fork name-matcher.ts:24401-24402,24966-24974.
#[test]
fn zut_js_family_this_field_parts() {
    for language in [Language::Typescript, Language::Javascript, Language::Tsx, Language::Jsx] {
        assert_eq!(ts_this_field_parts("this.next.register", language), Some(("next", "register")));
    }
}

// Fork :24401-24402,24966-24974 excludes markup and unrelated languages.
#[test]
fn zut_other_languages_have_no_parts() {
    for language in [Language::Vue, Language::Svelte, Language::Astro, Language::Python, Language::Rust] {
        assert_eq!(ts_this_field_parts("this.next.register", language), None);
    }
}

// Fork :24401-24402,24966-24974 requires this and a dotted call.
#[test]
fn zut_non_this_or_bare_name_has_no_parts() {
    assert_eq!(ts_this_field_parts("scheduler.shared.register", Language::Typescript), None);
    assert_eq!(ts_this_field_parts("register", Language::Typescript), None);
}

// Fork :24448-24454 sends private fields to the exclusive matcher.
#[test]
fn zut_private_field_parts() {
    for language in [Language::Typescript, Language::Javascript, Language::Tsx, Language::Jsx] {
        assert_eq!(ts_this_field_parts("this.#next.register", language), Some(("#next", "register")));
    }
}

// Fork :24455-24459 sends field elements to the exclusive matcher.
#[test]
fn zut_element_field_parts() {
    for language in [Language::Typescript, Language::Javascript, Language::Tsx, Language::Jsx] {
        assert_eq!(ts_this_field_parts("this.next[].register", language), Some(("next[]", "register")));
    }
}

// Fork :24455-24459 includes private field elements.
#[test]
fn zut_private_element_field_parts() {
    for language in [Language::Typescript, Language::Javascript, Language::Tsx, Language::Jsx] {
        assert_eq!(ts_this_field_parts("this.#next[].register", language), Some(("#next[]", "register")));
    }
}

// Fork :24452-24454 accepts only word characters in a private-field method, and excludes Vue.
#[test]
fn zut_private_field_rejects_dollar_method_and_vue() {
    assert_eq!(ts_this_field_parts("this.#next.$m", Language::Typescript), None);
    assert_eq!(ts_this_field_parts("this.#next.register", Language::Vue), None);
}

// Fork :24401-24402 accepts dots in the receiver, but not dollars.
#[test]
fn zut_dotted_field_and_dollar_method() {
    assert_eq!(ts_this_field_parts("this.a.b.register", Language::Typescript), Some(("a.b", "register")));
    assert_eq!(ts_this_field_parts("this.$x.m", Language::Typescript), None);
    assert_eq!(ts_this_field_parts("this.next.$m", Language::Typescript), Some(("next", "$m")));
}
