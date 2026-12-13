//! `parse_parenless`: the parts of a parenless Pascal name (`{read=FOnGet@TFoo}.FProvider.Value`).

use std::sync::OnceLock;

use regex::Regex;

use crate::parenless_mode::ParenlessMode;

/// The fork's `PARENLESS` (pascal-scope.ts:57).
fn parenless_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"^\{(call|read|ref|recv|args)(?:=([^@}]+))?(?:@([^}]+))?\}\.(.+)$").expect("literal regex")
    })
}

/// A parenless name's parts: its mode, the target a value is assigned to (after `=`), the routine's class (after
/// `@`) and the dotted path after the braces, one link each.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ParenlessRef {
    pub(crate) mode: ParenlessMode,
    pub(crate) target: Option<String>,
    pub(crate) class: Option<String>,
    pub(crate) path: Vec<String>,
}

/// The parts of `name`, or `None` when it is not written `{mode[=target][@Class]}.Path` (the fork's
/// `PARENLESS.exec`, pascal-scope.ts:83-88).
pub(crate) fn parse_parenless(name: &str) -> Option<ParenlessRef> {
    let caps = parenless_re().captures(name)?;
    let mode = match &caps[1] {
        "call" => ParenlessMode::Call,
        "read" => ParenlessMode::Read,
        "ref" => ParenlessMode::Ref,
        "recv" => ParenlessMode::Recv,
        _ => ParenlessMode::Args,
    };
    Some(ParenlessRef {
        mode,
        target: caps.get(2).map(|m| m.as_str().to_string()),
        class: caps.get(3).map(|m| m.as_str().to_string()),
        path: caps[4].split('.').map(str::to_string).collect(),
    })
}
