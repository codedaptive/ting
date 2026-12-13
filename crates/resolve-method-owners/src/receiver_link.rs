//! `receiver_link`: the link of a dotted receiver its value is named after.

/// The last link of a dotted receiver, or, when that is a constant (`Phase.CONTROLLERS`, `Foo.INSTANCE`), the type it
/// belongs to, the link before it (fork `receiverLink`).
pub fn receiver_link(receiver: &str) -> &str {
    let links: Vec<&str> = receiver.split('.').collect();
    let last = links[links.len() - 1];
    let constant = last.len() > 1
        && last.starts_with(|c: char| c.is_ascii_uppercase())
        && last[1..]
            .bytes()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_');
    if links.len() > 1 && constant {
        links[links.len() - 2]
    } else {
        last
    }
}
