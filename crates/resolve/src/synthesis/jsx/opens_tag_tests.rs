// codechi:test zut
use super::opens_tag::opens_tag;

#[test]
fn a_type_argument_list_opens_no_tag() {
    // 4fdda779 callback-synthesizer.ts:2248-2252: `useState<User>()`.
    assert!(!opens_tag("useState<User>()", 8, "User"));
}

#[test]
fn generic_type_parameters_open_no_tag() {
    // 4fdda779 callback-synthesizer.ts:2252-2254: `<Entry extends BaseEntity>({ data }) =>`.
    assert!(!opens_tag("x = <Entry extends BaseEntity>({ data }) =>", 4, "Entry"));
}

#[test]
fn a_tag_opens_after_space_or_a_return_against_it() {
    // 4fdda779 callback-synthesizer.ts:2251-2252, 2259.
    assert!(opens_tag("( <Card />", 2, "Card"));
    assert!(opens_tag("return<Card />", 6, "Card"));
    assert!(opens_tag("{return<Card />", 7, "Card"));
    assert!(!opens_tag("xreturn<Card />", 7, "Card"));
}
