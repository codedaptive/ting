// codechi:test zut
use super::name_end::name_end;

fn chars(s: &str) -> Vec<char> {
    s.chars().collect()
}

#[test]
fn reads_a_dashed_dotted_namespaced_name() {
    // 4fdda779 jsx-code.ts:71-74: `<my-el.x:y z` from 1 runs to the space at 10.
    assert_eq!(name_end(&chars("<my-el.x:y z"), 1), 10);
}

#[test]
fn stops_at_a_slash_or_the_end() {
    // 4fdda779 jsx-code.ts:71-74
    assert_eq!(name_end(&chars("<A/>"), 1), 2);
    assert_eq!(name_end(&chars("<Ab"), 1), 3);
}
