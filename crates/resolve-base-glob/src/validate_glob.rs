use super::glob_parse::collect_glob_captures;
use super::legacy_glob_octal;
use super::GlobNode;
use std::collections::HashMap;

/// Number captures by their opening positions, then resolve DecimalEscape and named-reference semantics.
/// Invalid RegExp syntax becomes Never, as picomatch.toRegex's default catch does, not a picomatch throw.
pub(super) fn validate_glob(node: &mut GlobNode, captures: &mut usize) {
    let metadata = collect_glob_captures(node);
    let mut invalid = !metadata.valid;
    let slots: HashMap<_, _> = metadata
        .slots
        .into_iter()
        .enumerate()
        .map(|(index, slot)| (slot, index + *captures))
        .collect();
    *captures += slots.len();
    let mut pending = vec![&mut *node];
    while let Some(node) = pending.pop() {
        match node {
            GlobNode::Program(nodes) | GlobNode::Sequence(nodes) | GlobNode::Alternate(nodes) => {
                pending.extend(nodes)
            }
            GlobNode::Capture { body, slot } | GlobNode::NamedCapture { body, slot, .. } => {
                *slot = slots[slot];
                pending.push(body);
            }
            GlobNode::Repeat { body, .. }
            | GlobNode::Look { body, .. }
            | GlobNode::LookBehind { body, .. } => pending.push(body),
            GlobNode::DecimalEscape(digits) => {
                let value = digits.iter().try_fold(0usize, |value, unit| {
                    value.checked_mul(10)?.checked_add(usize::from(*unit - 48))
                });
                *node = match value.filter(|value| *value > 0 && *value <= *captures) {
                    Some(value) => GlobNode::Backref(value - 1),
                    None => GlobNode::Literal(legacy_glob_octal(digits)),
                };
            }
            GlobNode::NamedBackref(name) => {
                *node = match metadata.names.get(name) {
                    Some(peers) => {
                        GlobNode::NamedBackrefs(peers.iter().map(|(slot, _)| slots[slot]).collect())
                    }
                    None if metadata.names.is_empty() => {
                        let mut text = vec![107];
                        if !name.is_empty() {
                            text.push(60);
                            text.extend_from_slice(name);
                            text.push(62);
                        }
                        GlobNode::Literal(text)
                    }
                    None => {
                        invalid = true;
                        GlobNode::Never
                    }
                };
            }
            _ => {}
        }
    }
    if invalid {
        *node = GlobNode::Never;
    }
}
