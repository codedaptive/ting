//! `Fit`: how a method's parameter types compare with a base method's (4fdda779, override-parameters.ts:34-35).

/// How two parameter types, or two lists of them, compare: alike, possibly alike, or told apart.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Fit {
    Same,
    Maybe,
    Differs,
}
