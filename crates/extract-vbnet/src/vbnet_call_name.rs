//! The callee a VB.NET call site names (4fdda779 tree-sitter.ts:5433-5485). `foo(args)` is ambiguous between a call
//! and an index read, so the grammar parses non-empty parentheses as `array_access_expression` (field `array`);
//! all three call shapes are call sites, and an index read on a collection simply never resolves to a callable.

use super::{is_vb_non_type_receiver, vb_receiver_path, vb_with_target};
use ::tree_sitter::Node;
use ::extract_base::tree_sitter::WalkSource;

/// `Validate` for `Validate(x)`, `_lines.Add` for `_lines.Add(x)` (a simple-identifier receiver qualifies the
/// member), `Refresh` for `Me.Refresh()`, and `x.Run` for `.Run()` in a `With x` block. None for a callee with no
/// static name: a parenthesized or chained receiver's result, or a `With` path through a .NET or built-in receiver.
pub(crate) fn vbnet_call_name(node: Node, source: &WalkSource<'_>) -> Option<String> {
    let callee = node.child_by_field_name("function").or_else(|| node.child_by_field_name("array"))?;
    let text = |n: Node| source.node_text(n).to_string();
    let name = match callee.kind() {
        "member_access_expression" => {
            let member = text(callee.child_by_field_name("member")?);
            let receiver = callee
                .child_by_field_name("object")
                .filter(|r| r.kind() == "identifier")
                .map(text)
                .filter(|r| !is_self_receiver(r));
            match receiver {
                Some(receiver) => format!("{receiver}.{member}"),
                None => member,
            }
        }
        "identifier" => text(callee),
        // Through a longer path (`Me._h`, `{T}` for `With DirectCast(o, T)`) the resolver types each link.
        "with_member_access_expression" => {
            let member = callee.named_child(0).filter(|m| m.kind() == "identifier")?;
            let receiver = vb_with_target(callee, source).and_then(|t| vb_receiver_path(t, source))?;
            if is_vb_non_type_receiver(&receiver) {
                return None;
            }
            if is_self_receiver(&receiver) {
                text(member)
            } else {
                format!("{receiver}.{}", text(member))
            }
        }
        _ => return None,
    };
    (!name.is_empty()).then_some(name)
}

/// `Me`, `MyBase` or `MyClass` in any case: the enclosing class, which a bare member name already reaches.
fn is_self_receiver(receiver: &str) -> bool {
    ["me", "mybase", "myclass"].iter().any(|word| receiver.eq_ignore_ascii_case(word))
}
