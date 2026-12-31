// codechi:test zit
use super::pascal_probe_tests_support::{find, with_broken_pascal, with_pascal};
use super::{PascalNameScope, PascalScope};

const BROKEN: &str = "unit Test;\ninterface\nimplementation\nprocedure TFoo.Bar(A: TList);\nvar B: TPanel;\nbegin\n  \
                      A.Items.Clear;\n  Ready;\n  X := ) ;\nend;\nprocedure Free;\nbegin\n  Done;\nend;\nend.";

fn scope(class_qn: Option<&str>, start_line: u32) -> PascalScope {
    PascalScope { class_qn: class_qn.map(str::to_string), routine: Some("run".into()), start_line, ..PascalScope::default() }
}

fn own(class_qn: Option<&str>) -> Option<PascalNameScope> {
    Some(PascalNameScope { class_qn: class_qn.map(str::to_string), routine: Some("run".into()), text: None })
}

/// The scope at (`row`, `column`, a UTF-8 byte column) of `BROKEN`, walked in `walked` (none: outside any code). The
/// walker's tree is UTF-16, so the node is found through the layer.
fn broken_at(walked: Option<PascalScope>, row: usize, column: usize) -> Option<PascalNameScope> {
    with_broken_pascal(BROKEN, |ctx, root| {
        ctx.pascal.scopes.extend(walked);
        let byte = ctx.line_starts[row] + column;
        ctx.pascal_scope_at(ctx.layer.descendant_for_byte_range(root, byte..byte).expect("a node"))
    })
}

// tree-sitter.ts:9942-9945: outside any code, nothing; on a clean tree, the innermost scope's class and routine.
#[test]
fn a_clean_tree_takes_the_walked_scope() {
    let found = with_pascal("program P;\nbegin\n  Ready;\nend.", |ctx, root| {
        let name = find(root, "identifier", 1);
        let outside = ctx.pascal_scope_at(name);
        ctx.pascal.scopes.push(scope(Some("TOuter"), 0));
        ctx.pascal.scopes.push(scope(Some("TFoo"), 0));
        (outside, ctx.pascal_scope_at(name))
    });
    assert_eq!(found, (None, own(Some("TFoo"))));
}

// tree-sitter.ts:9946-9962: on a broken tree, the last text header at or before the line, when after the walked
// routine's header; a region where the unit's code resumes only when the walked scope has no header.
#[test]
fn a_broken_tree_takes_the_text_header_before_the_name() {
    let bar = Some(PascalNameScope { class_qn: Some("TFoo".into()), routine: Some("bar".into()), text: Some(0) });
    assert_eq!(broken_at(Some(scope(None, 0)), 6, 2), bar);
    assert_eq!(broken_at(Some(scope(None, 5)), 6, 2), own(None));
    assert_eq!(broken_at(Some(scope(None, 2)), 9, 0), own(None));
    let resumed = Some(PascalNameScope { class_qn: None, routine: None, text: Some(1) });
    assert_eq!(broken_at(Some(scope(None, 0)), 9, 0), resumed);
    assert_eq!(broken_at(None, 6, 2), None);
}
