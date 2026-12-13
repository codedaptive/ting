//! `split_chain_call`: the two halves of the extractor's chained-call name.

/// The inner call and the method of a call on a call's result, which the extractor names `<inner>().<method>`
/// (fork `/^(.+)\(\)\.(\w+)$/`): `Foo.make().bar` gives `("Foo.make", "bar")`, `Foo().bar` gives `("Foo", "bar")`.
/// `None` for any other name; the method is ASCII letters, digits and `_`.
pub(crate) fn split_chain_call(name: &str) -> Option<(&str, &str)> {
    let at = name.rfind("().")?;
    let (inner, method) = (&name[..at], &name[at + 3..]);
    let word = !method.is_empty()
        && method
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_');
    (!inner.is_empty() && word).then_some((inner, method))
}
