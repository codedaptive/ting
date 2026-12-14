//! Track where each binding is in scope. Keep the identity of parameter slots and shadowed locals.
use super::{Node, Text};

use super::pattern::pattern;

struct Binding<'a> {
    name: &'a str,
    declaration: usize,
    start: usize,
    end: usize,
}

pub(super) struct Bindings<'a>(Vec<Binding<'a>>);

impl<'a> Bindings<'a> {
    pub fn collect(body: Node, text: Text<'_, 'a>, python: bool) -> Self {
        let mut bindings = Vec::new();
        let mut external = vec![];
        let mut stack = vec![(body.parent().unwrap(), body)];
        while let Some((n, scope)) = stack.pop() {
            let field = |key| n.child_by_field_name(key);
            let mut local = scope;
            let mut start = n.end_byte();
            let target = match n.kind() {
                "function_item" | "function_definition" | "lambda" | "closure_expression" => {
                    local = field("body").unwrap_or(n);
                    start = local.start_byte();
                    field("parameters")
                }
                "block" if !python => {
                    local = n;
                    None
                }
                "global_statement" | "nonlocal_statement" => {
                    for id in (0..n.named_child_count()).filter_map(|i| n.named_child(i)) {
                        external.push((text(id), scope.start_byte(), scope.end_byte()));
                    }
                    None
                }
                "let_declaration" => field("pattern"),
                "for_expression" | "let_condition" | "match_arm" => {
                    let area = if n.kind() == "let_condition" {
                        n.parent().unwrap_or(n)
                    } else {
                        n
                    };
                    start = field("body")
                        .or_else(|| field("value").filter(|_| n.kind() == "match_arm"))
                        .map_or(n.end_byte(), |b| b.start_byte());
                    local = area.child_by_field_name("consequence").unwrap_or(area);
                    field("pattern")
                }
                "for_in_clause" => {
                    local = n.parent().unwrap_or(n);
                    start = local.start_byte();
                    field("left")
                }
                "assignment" | "augmented_assignment" | "for_statement" | "named_expression" if python => {
                    start = scope.start_byte();
                    field("left").or_else(|| field("name"))
                }
                _ => None,
            };
            if let Some(target) = target {
                let mut names = vec![];
                pattern(target, &mut names);
                for id in names {
                    let name = text(id);
                    // A bare Rust variant or constant in a pattern is not a binding.
                    if !python
                        && matches!(n.kind(), "match_arm" | "let_condition")
                        && name.starts_with(char::is_uppercase)
                    {
                        continue;
                    }
                    if python
                        && bindings
                            .iter()
                            .any(|b: &Binding| b.name == name && b.start == start && b.end == local.end_byte())
                    {
                        continue;
                    }
                    bindings.push(Binding {
                        name,
                        declaration: id.start_byte(),
                        start,
                        end: local.end_byte(),
                    });
                }
            }
            stack.extend(
                (0..n.named_child_count())
                    .rev()
                    .filter_map(|i| n.named_child(i))
                    .map(|c| (c, local)),
            );
        }
        bindings.retain(|b| !external.contains(&(b.name, b.start, b.end)));
        Self(bindings)
    }

    pub fn slot(&self, n: Node, token: &str) -> Option<usize> {
        if !matches!(n.kind(), "identifier" | "self") {
            return None;
        }
        let parent = n.parent()?;
        if matches!(
            parent.kind(),
            "scoped_identifier"
                | "scoped_type_identifier"
                | "macro_invocation"
                | "lifetime"
                | "shorthand_field_initializer"
        ) || parent.child_by_field_name("attribute") == Some(n)
            || parent.kind() == "keyword_argument" && parent.child_by_field_name("name") == Some(n)
            || parent.kind() == "token_tree"
                && (n.prev_sibling().is_some_and(|p| matches!(p.kind(), "." | "::"))
                    || n.next_sibling().is_some_and(|p| matches!(p.kind(), "::" | "!")))
        {
            return None;
        }
        let at = n.start_byte();
        self.0
            .iter()
            .rposition(|b| b.name == token && (at == b.declaration || at >= b.start && at < b.end))
    }
}
