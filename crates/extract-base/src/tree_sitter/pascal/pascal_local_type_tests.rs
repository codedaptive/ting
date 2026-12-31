// codechi:test zit
use super::pascal_probe_tests_support::with_pascal;
use super::{PascalScope, PascalTextRoutine};
use std::collections::HashMap;

fn locals(pairs: &[(&str, Option<&str>)]) -> HashMap<String, Option<String>> {
    pairs.iter().map(|(name, ty)| (name.to_string(), ty.map(str::to_string))).collect()
}

// tree-sitter.ts:9926-9932: the innermost walked scope that declares the name wins, its type or `None` (declared
// with no class); then the text header's declarations; undeclared is `None` of the outer option.
#[test]
fn the_innermost_declaration_wins_then_the_texts() {
    let found = with_pascal("program P;\nbegin\nend.", |ctx, _| {
        ctx.pascal.scopes.push(PascalScope { locals: locals(&[("a", Some("TOuter")), ("b", Some("TB"))]), ..Default::default() });
        ctx.pascal.scopes.push(PascalScope { locals: locals(&[("a", None)]), ..Default::default() });
        let text = PascalTextRoutine { locals: locals(&[("b", Some("TText")), ("c", Some("TC"))]), ..Default::default() };
        ctx.pascal.text_routines = Some(vec![PascalTextRoutine::default(), text]);
        ["a", "b", "c", "d"].map(|name| ctx.pascal_local_type(name, Some(1)))
    });
    assert_eq!(found, [Some(None), Some(Some("TB".into())), Some(Some("TC".into())), None]);
}

// Without a text header (a routine the tree parsed) the text's declarations are not seen.
#[test]
fn no_text_header_sees_no_text_declarations() {
    let found = with_pascal("program P;\nbegin\nend.", |ctx, _| {
        let text = PascalTextRoutine { locals: locals(&[("c", Some("TC"))]), ..Default::default() };
        ctx.pascal.text_routines = Some(vec![text]);
        ctx.pascal_local_type("c", None)
    });
    assert_eq!(found, None);
}
