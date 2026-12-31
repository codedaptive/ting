// codechi:test zit
use super::pascal_probe_tests_support::{find, with_pascal};
use super::PascalScope;
use std::collections::HashMap;

const BODY: &str = "program P;\nbegin\n  var X := TStringList.Create;\n  var Y: TFoo;\n  var Z: TBar := TFoo.Create;\n  var W := TFoo.Build;\n  for I := 0 to 1 do Work(I);\n  for S in L do Work(S);\n  try\n    Work(1);\n  except\n    on E: EFoo do Work(E);\n  end;\nend.";

/// The locals of a scope that starts with `before`, once `kind` #`nth` is declared in it.
fn declare(kind: &str, nth: usize, before: &[(&str, Option<&str>)]) -> HashMap<String, Option<String>> {
    with_pascal(BODY, |ctx, root| {
        let locals = before.iter().map(|(n, t)| (n.to_string(), t.map(str::to_string))).collect();
        ctx.pascal.scopes.push(PascalScope { locals, ..PascalScope::default() });
        ctx.declare_pascal_inline(find(root, kind, nth));
        ctx.pascal.scopes.pop().unwrap().locals
    })
}

fn local(locals: &HashMap<String, Option<String>>, name: &str) -> Option<Option<String>> {
    locals.get(name).cloned()
}

// tree-sitter.ts:9420-9432: a written type, else the class a `TFoo.Create` value creates.
#[test]
fn an_inline_var_takes_its_written_type_or_the_class_it_creates() {
    assert_eq!(local(&declare("varAssignDef", 0, &[]), "x"), Some(Some("TStringList".into())));
    assert_eq!(local(&declare("varDef", 0, &[]), "y"), Some(Some("TFoo".into())));
    assert_eq!(local(&declare("varAssignDef", 1, &[]), "z"), Some(Some("TBar".into())));
}

// Only `Create` (any case) makes a constructor call: `TFoo.Build` gives no type.
#[test]
fn a_value_that_is_no_create_call_gives_no_type() {
    assert_eq!(local(&declare("varAssignDef", 2, &[]), "w"), Some(None));
}

// tree-sitter.ts:9433-9438, 9440-9442: loop variables have no type; a handler's variable has its exception's.
#[test]
fn loop_and_handler_variables_join_the_locals() {
    assert_eq!(local(&declare("for", 0, &[]), "i"), Some(None));
    assert_eq!(local(&declare("foreach", 0, &[]), "s"), Some(None));
    assert_eq!(local(&declare("exceptionHandler", 0, &[]), "e"), Some(Some("EFoo".into())));
}

// tree-sitter.ts:9417-9418: a loop over a variable the `var` section declares keeps its type.
#[test]
fn a_loop_over_a_declared_variable_keeps_its_type() {
    let locals = declare("for", 0, &[("i", Some("Integer"))]);
    assert_eq!(local(&locals, "i"), Some(Some("Integer".into())));
}

#[test]
fn a_typed_declaration_replaces_an_earlier_one() {
    let locals = declare("varDef", 0, &[("y", Some("TOld"))]);
    assert_eq!(local(&locals, "y"), Some(Some("TFoo".into())));
}

// Without a scope there are no locals to join, and a statement that declares nothing adds none.
#[test]
fn no_scope_or_no_declaration_changes_nothing() {
    let scopes = with_pascal(BODY, |ctx, root| {
        ctx.declare_pascal_inline(find(root, "varDef", 0));
        ctx.pascal.scopes.len()
    });
    assert_eq!(scopes, 0);
    assert_eq!(declare("exprCall", 0, &[("q", None)]), HashMap::from([("q".to_string(), None)]));
}
