//! `ScalaShape`: how a bare Scala name is written at its site.

/// How a Scala reference's name is written on its line (fork `name-matcher.ts:7678-7684`). Read by `ScalaShape::read`.
#[derive(Debug, PartialEq)]
pub(crate) enum ScalaShape {
    /// The line cannot be read or does not write the name: every candidate is kept.
    Unread,
    /// A later link of a chain (`fa.iterator.map(f)`: the extractor keeps one receiver level, the line still shows
    /// the dot), with the receiver it is written on (`scala_receiver_name`).
    Chain(String),
    /// Written without a receiver.
    Bare,
}
