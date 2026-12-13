use resolve_go_memo::GoTypeRef;
use resolve_go_types::GoTypeText;

/// The fork's `GoReceiverDecl` (name-matcher.ts:26112-26132). Each field's outer `None` is the fork's unset
/// (`undefined`); an inner `None` is its `null`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct GoReceiverDecl {
    /// The type as the declaration spells it (`pkg.Type`, `*server`): its qualifier says which package declares it.
    pub raw: Option<String>,
    /// The file `raw` is written in when it is not the call's: a callee's signature spells a result's type.
    pub file: Option<String>,
    /// The type of the call's or conversion's value a local's declaration gives it; `Some(None)` for one with no
    /// project method.
    pub valued: Option<Option<GoTypeText>>,
    /// For a local bound from a type assertion, the project type Go finds for it; `Some(None)` for one with no
    /// method the project declares.
    pub asserted: Option<Option<GoTypeRef>>,
    /// The named type a parameter or local's declaration in scope writes (`clock.PassiveClock`, `Store`);
    /// `Some(None)` for a type literal.
    pub declared: Option<Option<String>>,
    /// The 1-based line the declaration patterns read the type on.
    pub line: Option<usize>,
}
