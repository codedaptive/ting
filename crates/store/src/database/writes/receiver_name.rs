pub(in crate::database) fn receiver_name(name: &str) -> bool {
    let mut bytes = name.bytes();
    bytes
        .next()
        .is_some_and(|b| b.is_ascii_alphabetic() || b"_$".contains(&b))
        && bytes.all(|b| b.is_ascii_alphanumeric() || b"_$".contains(&b))
}
