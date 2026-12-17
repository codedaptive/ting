// codechi:test zut
use super::handler_call_names::handler_call_names;

// Fork express.ts:64-83.
#[test]
fn zut_receivers_optional_chains_expression_members_and_order() {
    assert_eq!(handler_call_names("userService ?. load(); a.b().c(); userService.load(); util . save();"), ["userService.load", "a.b", "util.save"]);
}

// Fork express.ts:41-50,53-55,64-83.
#[test]
fn zut_keywords_declarations_and_reserved_methods_are_filtered() {
    assert_eq!(handler_call_names("if (ready) { function helper() {} service.delete(); delete(item); service.find(); next(); work(); }"), ["service.delete", "work"]);
}
