// codechi:test zut
//! `UNATTENDED_PROGRAM_NAME` is the product's one command name, `ccting`, a bare command name.

use super::UNATTENDED_PROGRAM_NAME;

#[test]
fn zut_it_names_ccting() {
    assert_eq!(UNATTENDED_PROGRAM_NAME, "ccting");
}
