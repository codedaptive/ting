// codechi:test rit
//! Function members a JS file assigns through a prototype.

use super::js_file_assigns_member::js_file_assigns_member;
use ::resolve_base::context::MemoryContext;

fn assigns(text: &str, name: &str) -> bool {
    let mut ctx = MemoryContext::default();
    ctx.add_file("bundle.js", text);
    js_file_assigns_member("bundle.js", name, &ctx)
}

#[test]
fn zut_a_prototype_function_assignment_names_its_member() {
    // name-matcher.ts:25575: `.prototype.<name> = [async] function`.
    assert!(assigns("Sha256.prototype.update = function (d) {};", "update"));
    assert!(assigns("A.prototype.$load=async function(){}", "$load"));
    assert!(assigns("x.prototype.a = function(){};\ny.prototype.b = function(){};", "b"));
}

#[test]
fn zut_other_members_values_and_unread_files_do_not() {
    assert!(!assigns("Sha256.prototype.update = function (d) {};", "digest"));
    assert!(!assigns("Sha256.prototype.update = (d) => d;", "update"));
    assert!(!assigns("Sha256.prototype.update = functional;", "update"));
    assert!(!assigns("Sha256.update = function (d) {};", "update"));
    assert!(!js_file_assigns_member("missing.js", "update", &MemoryContext::default()));
}
