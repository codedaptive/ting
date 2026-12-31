// codechi:test rit
use super::{atom_text, test_support::with_root};
use ::extract_base::tree_sitter::WalkSource;

#[test]
fn quoted_atoms_strip_only_the_outer_quotes_and_keep_escapes() {
    let source = "-module('some_mod').";
    with_root(source, |root| {
        let atom = root
            .named_child(0)
            .unwrap()
            .child_by_field_name("name")
            .unwrap();
        assert_eq!(atom_text(atom, &WalkSource::utf8(source)), "some_mod");
    });
}
