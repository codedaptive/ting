//! `vbnet_std_method_name`: is a name one of .NET's standard method names, in any case?

use crate::csharp_std_method_name::CSHARP_STD_METHODS;

/// The fork's `VBNET_STD_METHODS` (name-matcher.ts:6723-6724): C#'s list (`CSHARP_STD_METHODS`) lowercased, and the
/// name lowercased before the lookup (`isStdMethodName`, :6855-6857), since VB.NET names are case-insensitive:
/// `tostring` and `TOSTRING` are `ToString`. Both sides are lowercased by Unicode's rules, as the fork's
/// `toLowerCase` does.
pub(crate) fn vbnet_std_method_name(name: &str) -> bool {
    CSHARP_STD_METHODS
        .iter()
        .any(|std| std.chars().flat_map(char::to_lowercase).eq(name.chars().flat_map(char::to_lowercase)))
}
