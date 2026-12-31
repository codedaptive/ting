// codechi:test rit
//! Receiver-only uses, fork name-matcher.ts:4387-4406.

use super::uses_name_only_as_receiver::uses_name_only_as_receiver;
use ::resolve_base::context::MemoryContext;

fn check(source: &str) -> bool {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.js", source);
    uses_name_only_as_receiver("self", "a.js", &ctx)
}

#[test]
fn zut_dot_receiver() { assert!(check("self.register()")); }
#[test]
fn zut_bracket_receiver() { assert!(check("self ['x']")); }
#[test]
fn zut_optional_receiver() { assert!(check("self?.register()")); }
#[test]
fn zut_typeof_use() { assert!(check("typeof self")); }
#[test]
fn zut_property_is_not_a_mention() { assert!(check("x.self")); }
#[test]
fn zut_comment_is_not_a_mention() { assert!(check("// var self = this\nself.x")); }
#[test]
fn zut_string_is_not_a_mention() { assert!(check("'self'; self.x")); }
#[test]
fn zut_double_dot_is_not_receiver() { assert!(!check("self..x")); }
#[test]
fn zut_binding_is_not_receiver() { assert!(!check("var self = this; self.x")); }
#[test]
fn zut_identifier_suffix_is_not_mention() { assert!(check("myself; selfhood")); }
#[test]
fn zut_hash_property_is_not_mention() { assert!(check("x.#self")); }
#[test]
fn zut_no_occurrence() { assert!(check("other()")); }
#[test]
fn zut_missing_file() {
    assert!(uses_name_only_as_receiver("self", "missing.js", &MemoryContext::default()));
}
#[test]
fn zut_dollar_before_typeof_still_counts_as_typeof() { assert!(check("$typeof self")); }
