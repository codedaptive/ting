use super::{Node, Text};

/// Keep operators, keywords, literals and block boundaries. Repeated identifiers retain their identity.
pub fn body(node: Node, source: Text, python: bool) -> (String, usize) {
    use sha2::{Digest, Sha256};
    let mut count = 0;
    let names = super::bindings::Bindings::collect(node, source, python);
    let mut out = String::new();
    out.push(if python { 'p' } else { 'r' });
    let mut stack = vec![(node, false)];
    while let Some((n, end)) = stack.pop() {
        if end {
            out.push(']');
            continue;
        }
        let kind = n.kind();
        if kind.contains("comment") {
            continue;
        }
        let literal = matches!(
            kind,
            "string" | "string_literal" | "raw_string_literal" | "char_literal"
        );
        if n.child_count() > 0 && !literal {
            out.push('[');
            out.push_str(kind);
            stack.push((n, true));
            for i in (0..n.child_count()).rev() {
                if let Some(child) = n.child(i) {
                    stack.push((child, false));
                }
            }
        } else {
            count += 1;
            let token = source(n);
            out.push('|');
            if let Some(id) = names.slot(n, token) {
                out.push_str(&format!("#{id}"));
            } else {
                out.push_str(&format!("{}:{token}", token.len()));
            }
        }
    }
    (format!("{:x}", Sha256::digest(out)), count)
}
