//! `DartPartOf`: what a `part of` directive names.

/// The library a part's `part of` names (fork `DartDirectives.partOf`, `dart-libraries.ts:72`): by URI
/// (`part of 'main.dart';`) or by library name (`part of app.named;`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DartPartOf {
    Uri(String),
    Name(String),
}
