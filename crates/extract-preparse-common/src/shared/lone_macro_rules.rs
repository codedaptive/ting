//! `LoneMacroRules`: the fork's `LoneMacroRules` (`languages/c-cpp.ts`), how a language's code reads around a macro
//! alone on its line.

/// What the code after a lone macro may start with besides a letter (`next_code`), and whether a macro that is a
/// body's only statement, below a line ending `{` and above code starting `}`, stays (`keeps_sole_statement`).
pub struct LoneMacroRules {
    pub(crate) next_code: &'static [u8],
    pub(crate) keeps_sole_statement: bool,
}

impl LoneMacroRules {
    /// C's and C++'s (`C_LONE_MACROS`, `/[A-Za-z_#{}~]/`).
    pub const C: Self = Self { next_code: b"_#{}~", keeps_sole_statement: false };
    /// Objective-C's (`OBJC_LONE_MACROS`, `/[A-Za-z_#{}~@]/`): the next code may be a directive, like the
    /// `@interface` below `NS_ASSUME_NONNULL_BEGIN`. A macro that is a method's whole body (ObjFW's
    /// `{ OF_UNRECOGNIZED_SELECTOR }`) stays: blanking it changed how the parser recovered from an earlier misread,
    /// and the methods below it lost their calls.
    pub(crate) const OBJC: Self = Self { next_code: b"_#{}~@", keeps_sole_statement: true };
}
