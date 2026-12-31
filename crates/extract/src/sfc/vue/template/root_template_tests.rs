// codechi:test zut
use super::root_template;

fn content(s: &[u8]) -> Option<&[u8]> {
    root_template(s).map(|r| &s[r])
}

#[test]
fn the_root_template_with_nested_ones_counted() {
    let s = b"<template>\n  <template v-if=\"a > b\"><i/></template>\n  <template #x />\n</template>\n<template>y</template>";
    assert_eq!(content(s), Some(&b"\n  <template v-if=\"a > b\"><i/></template>\n  <template #x />\n"[..]));
}

#[test]
fn an_unclosed_root_runs_to_the_end_and_self_closed_or_closing_tags_do_not_open_one() {
    assert_eq!(content(b"</template><template/><template>abc"), Some(&b"abc"[..]));
    assert_eq!(content(b"<templates>x</templates>"), None);
}

#[test]
fn a_template_in_another_language_is_none() {
    assert_eq!(content(b"<template lang=\"pug\">\ndiv\n</template>"), None);
    assert_eq!(content(b"<template lang=HTML>x</template>"), Some(&b"x"[..]));
}
