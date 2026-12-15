use ::extract_base::tree_sitter::{is_word_name, RUST_RECEIVER_CHAIN_MAX_LINKS};

/// The receiver of the next `.m(..)` in a chain, mirroring the receiver kinds kernel/src/rustlang.rs extract_call
/// and receiver_chain tell apart.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum CallReceiver {
    /// A plain name or `self`, with no link yet: `x`, `self`.
    Root(String),
    /// Fields and method calls on a name or `self`, as the kernel writes them (`x.a.b()`), with their link count.
    Chain { text: String, links: usize },
    /// A call of a `::` path: `Foo::new` for `Foo::new()`.
    PathCall(String),
    /// A literal: a method called on it is no call at all.
    Literal,
    /// A `macro_rules!` metavariable (`$o`), unknown until expansion: nothing on it is named.
    Metavariable,
    /// Anything else: a method called on it is named by its bare name.
    Other,
}

/// `receiver` followed by `.link` (a field, a tuple index such as `0`), or by `.link(..)` when `call`. A chain
/// keeps growing only from an ASCII name or `self` through ASCII-named links, as receiver_chain accepts them;
/// any other step makes the receiver `Other`, except that a metavariable stays one. A chain
/// already `RUST_RECEIVER_CHAIN_MAX_LINKS` links long becomes `Other`, as the kernel stops its chain there.
pub(crate) fn extend_receiver(receiver: CallReceiver, link: &str, call: bool) -> CallReceiver {
    let valid = is_word_name(link)
        || (!call && !link.is_empty() && link.bytes().all(|byte| byte.is_ascii_digit()));
    let written = if call {
        format!("{link}()")
    } else {
        link.to_string()
    };
    match receiver {
        CallReceiver::Root(root) if valid && is_word_name(&root) => CallReceiver::Chain {
            text: format!("{root}.{written}"),
            links: 1,
        },
        CallReceiver::Chain { text, links } if valid && links < RUST_RECEIVER_CHAIN_MAX_LINKS => {
            CallReceiver::Chain {
                text: format!("{text}.{written}"),
                links: links + 1,
            }
        }
        CallReceiver::Metavariable => CallReceiver::Metavariable,
        _ => CallReceiver::Other,
    }
}
