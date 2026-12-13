//! `OBJC_MEMBER_TYPE`: the class a member declaration writes, as a pattern piece.

/// A declared class as a member declaration writes it (fork `OBJC_MEMBER_TYPE`, name-matcher.ts:8482-8486): past
/// qualifiers, with its type arguments, protocol list or ObjFW's `OF_GENERIC(…)` after it, up to the `*`
/// (`OFObject <OFHTTPClientDelegate> *`, `OFArray OF_GENERIC(OFString *) *`, `IBOutlet UIImageView *`). Group 1 is
/// the class. `\w` is spelled ASCII, as JavaScript reads it.
pub(crate) const OBJC_MEMBER_TYPE: &str = r"(?:(?:__strong|__weak|__unsafe_unretained|__block|const|volatile|IBOutlet|IBInspectable)\s+)*([A-Z][A-Za-z0-9_]*)\s*(?:<[^;{}]*?>\s*|[A-Z][A-Z0-9_]*\s*\([^;{}]*?\)\s*)?\*";
