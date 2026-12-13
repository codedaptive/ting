//! `looks_like_pascal_include`: whether an `.inc` file is a Pascal include rather than a PHP one.

use std::sync::LazyLock;

use regex::Regex;

/// A PHP open tag: `<?php` in any case, or the short echo `<?=` (never `<?xml`).
static PHP_OPEN_TAG: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"(?i)<\?(?:php|=)").ok());

/// A line start: indentation and the BOM Windows editors write.
const LINE: &str = r"^[ \t\x{FEFF}]*";
const NAME: &str = r"[a-z_][0-9A-Za-z_]*(?:<[^>\n]*>)?";
const QNAME: &str = r"[a-z_][0-9A-Za-z_.]*(?:<[^>\n]*>)?";
const COMMENT: &str = r"(?://[^\n]*|\{[^$}\n][^}\n]*\}[ \t]*)?";

/// A section keyword's break: the rest of its line and any blank or comment-only lines, up to the first declaration.
fn section_break() -> String {
    format!(r"[ \t]*{COMMENT}(?:\r?\n[ \t]*{COMMENT})+")
}

/// One Pascal line shape, case-insensitive and per line (`R`: a CRLF ends a line as it does for JavaScript's `m`).
/// `[0-9A-Za-z_]` and `(?-u:\b)` keep JavaScript's ASCII `\w` and `\b`. The shapes are fixed; one that did not
/// compile would match nothing.
fn pascal_line(shape: &str) -> Option<Regex> {
    Regex::new(&format!("(?imR){LINE}{shape}")).ok()
}

/// Line shapes only Pascal writes, any one of which makes an untagged `.inc` Pascal. Each leans on Pascal's own
/// punctuation, so JavaScript, SourcePawn, C++, VBScript, Smarty, Makefiles and prose that share a keyword stay out.
static SIGNALS: LazyLock<Vec<Option<Regex>>> = LazyLock::new(|| {
    let brk = section_break();
    vec![
        // A compiler directive with an argument, a bare `{$ELSE}`/`{$ENDIF}`/`{$IFEND}`, a switch (`{$R-}`), or
        // the `{%MainUnit x.pp}` line Lazarus opens its include files with.
        pascal_line(
            r"\{(?:\$(?:[a-z][0-9A-Za-z_]*[ \t]+[^\s}]|(?:else|endif|ifend)[ \t]*\}|[a-z][+-][,}])|%MainUnit(?-u:\b))",
        ),
        // A routine header closed by `;`; a function's result type after its parameters.
        pascal_line(&format!(
            r"(?:class[ \t]+)?(?:(?:procedure|constructor|destructor)[ \t]+{QNAME}[ \t]*(?:\([^()]*\)[ \t]*)?|function[ \t]+{QNAME}[ \t]*(?:(?:\([^()]*\)[ \t]*)?:[ \t]*[0-9A-Za-z_.]+(?:<[^>\n]*>)?[ \t]*)?);"
        )),
        pascal_line(r"unit[ \t]+[a-z_][0-9A-Za-z_.]*[ \t]*;"),
        pascal_line(r"uses\s+[a-z_][0-9A-Za-z_.]*(?:\s*,\s*[a-z_][0-9A-Za-z_.]*)*\s*;"),
        // A `const` section, then `X = ...` / `X: T = ...`; or a typed constant on one line.
        pascal_line(&format!(
            r"(?:const|resourcestring)(?:{brk}[a-z_][0-9A-Za-z_]*[ \t]*(?::[^=;:\n]+)?=|[ \t]+[a-z_][0-9A-Za-z_]*[ \t]*:[^=;:\n]+=)"
        )),
        // A `var` section: `G, H: Integer;`. The fork's `:(?!:)` (not a `::` scope) is written without lookahead.
        pascal_line(&format!(
            r"(?:var|threadvar)(?:{brk}|[ \t]+)[a-z_][0-9A-Za-z_]*(?:[ \t]*,[ \t]*[a-z_][0-9A-Za-z_]*)*[ \t]*:(?:[^:;\n][^;\n]*)?;"
        )),
        // A `type` section, then `TFoo =`; or `type TFoo = class...` on one line.
        pascal_line(&format!(
            r"type(?:{brk}{NAME}[ \t]*=|[ \t]+{NAME}[ \t]*=[ \t]*(?:packed[ \t]+)?(?:class|record|object|interface|dispinterface|set[ \t]+of|array|reference[ \t]+to|procedure|function)(?-u:\b))"
        )),
    ]
});

/// A `begin` ... `end;` block: both halves are needed, so neither alone flips a file.
static BEGIN: LazyLock<Option<Regex>> = LazyLock::new(|| pascal_line(r"begin(?-u:\b)"));
static END: LazyLock<Option<Regex>> = LazyLock::new(|| pascal_line(r"end[ \t]*[;.][ \t]*$"));

/// The fork's `looksLikePascalInclude`. A PHP include always opens a PHP tag somewhere, so a tag anywhere keeps the
/// file PHP. Without one, a Pascal-only line shape, or a `begin` ... `end;` pair, makes it Pascal; anything else keeps
/// the PHP mapping rather than handing a C, assembly or ASP `.inc` to the Pascal grammar. Decided per file from its
/// own bytes, so a full index, a sync of one edited include and a re-index always agree.
pub(super) fn looks_like_pascal_include(source: &str) -> bool {
    if PHP_OPEN_TAG.as_ref().is_some_and(|re| re.is_match(source)) {
        return false;
    }
    if SIGNALS.iter().flatten().any(|signal| signal.is_match(source)) {
        return true;
    }
    let matches = |re: &Option<Regex>| re.as_ref().is_some_and(|re| re.is_match(source));
    matches(&BEGIN) && matches(&END)
}
