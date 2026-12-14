use super::{Node, Text};

pub(super) fn pattern<'t>(n: Node<'t>, out: &mut Vec<Node<'t>>) {
    match n.kind() {
        "identifier" | "self" => out.push(n),
        "parameter" | "default_parameter" | "typed_default_parameter" | "field_pattern" => {
            if let Some(p) = n
                .child_by_field_name("pattern")
                .or_else(|| n.child_by_field_name("name"))
            {
                pattern(p, out);
            }
        }
        "typed_parameter" | "self_parameter" => {
            if let Some(first) = n.named_child(0) {
                pattern(first, out);
            }
        }
        "parameters"
        | "lambda_parameters"
        | "closure_parameters"
        | "tuple_pattern"
        | "slice_pattern"
        | "pattern_list"
        | "list_pattern"
        | "mut_pattern"
        | "ref_pattern"
        | "reference_pattern"
        | "tuple_struct_pattern"
        | "struct_pattern"
        | "list_splat_pattern"
        | "dictionary_splat_pattern"
        | "captured_pattern"
        | "match_pattern"
        | "or_pattern" => {
            for c in (0..n.named_child_count()).filter_map(|i| n.named_child(i)) {
                if Some(c) != n.child_by_field_name("type") {
                    pattern(c, out);
                }
            }
        }
        _ => {}
    }
}

pub(super) fn parameters<'a>(n: Node, text: Text<'_, 'a>) -> Vec<&'a str> {
    let mut names = vec![];
    pattern(n, &mut names);
    names.into_iter().map(text).collect()
}
