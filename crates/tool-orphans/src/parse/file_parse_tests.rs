// codechi:test zut
use crate::parse::FileParse;

#[test]
fn default_file_parse_has_no_declarations_or_cfg_ranges() {
    let parsed = FileParse::default();
    assert!(parsed.decls.is_empty());
    assert!(parsed.cfg_test.is_empty());
}
