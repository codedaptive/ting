//! VB.NET receivers no project type can be named (4fdda779 tree-sitter.ts:420-427, VB_NON_TYPE_RECEIVERS).

const NON_TYPE_ROOTS: [&str; 20] = [
    "Global", "System", "Microsoft", "My", "Boolean", "Byte", "Char", "Date", "Decimal", "Double", "Integer", "Long",
    "Object", "SByte", "Short", "Single", "String", "UInteger", "ULong", "UShort",
];

/// Whether the first segment of `receiver` is a namespace root (`System.IO.Path`, `My.Settings`, `Global.X`) or a
/// built-in type keyword (`String.Empty`, `Integer.MaxValue`), in any case. A read or call through one is never sent.
pub(crate) fn is_vb_non_type_receiver(receiver: &str) -> bool {
    let head = receiver.split('.').next().unwrap_or(receiver);
    NON_TYPE_ROOTS.iter().any(|root| head.eq_ignore_ascii_case(root))
}
