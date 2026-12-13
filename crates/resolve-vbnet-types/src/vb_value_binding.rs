//! `vb_value_binding`: what a VB.NET local initialized with an expression is.

use std::sync::LazyLock;

use regex::Regex;

use crate::read_vb_type::read_vb_type;
use crate::split_vb_args::split_vb_args;
use crate::vb_close_paren::vb_close_paren;
use crate::vb_binding::VbBinding;
use crate::vb_type::VbType;

static CREATED: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"(?i)^New\s+").ok());
static CAST: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"(?i)^(?:DirectCast|TryCast|CType)\s*\(").ok());
/// A conversion function's call; the fork matches its leading `C` with case.
static CONVERSION: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"^(C[A-Za-z]+)\s*\(").ok());
/// `obj.Member` or `Member`, the start of a call or a read.
static CALL: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"^(?:([A-Za-z_][A-Za-z0-9_]*)\s*\.\s*)?([A-Za-z_][A-Za-z0-9_]*)\s*").ok()
});

/// What a local initialized with `expr` (`Dim x = expr`) is, reading only up to a statement-separating ` :`: the
/// type it creates (`New T(…)`, never an array), casts to (`DirectCast(v, T)`), a string literal's `String`, a
/// conversion function's type (`CInt(…)` is `Integer`), the call or read that is the whole value
/// (`obj.Member(…)`, `Member`), else `Unknown` (fork `valueBinding`, vbnet-receivers.ts:304-334).
pub fn vb_value_binding(expr: &str) -> VbBinding {
    let e = statement(expr).trim();
    let typed = |t: Option<VbType>| t.map_or(VbBinding::Unknown, VbBinding::Type);
    if let Some(m) = CREATED.as_ref().and_then(|re| re.find(e)) {
        return typed(read_vb_type(e, m.end()).map(|t| VbType { array: false, ..t }));
    }
    if let Some(m) = CAST.as_ref().and_then(|re| re.find(e)) {
        let args = split_vb_args(e, m.end() - 1);
        return typed(args.filter(|a| a.len() == 2).and_then(|a| read_vb_type(&a[1], 0)));
    }
    if e.strip_prefix('$').unwrap_or(e).starts_with("\"\"") {
        return typed(Some(VbType { name: "String".to_string(), ..VbType::default() }));
    }
    let converted = CONVERSION
        .as_ref()
        .and_then(|re| re.captures(e))
        .and_then(|c| conversion(&c.get(1)?.as_str().to_lowercase()));
    if let Some(name) = converted {
        return typed(Some(VbType { name: name.to_string(), ..VbType::default() }));
    }
    CALL.as_ref().and_then(|re| re.captures(e)).and_then(|c| {
        let rest = &e[c.get(0)?.end()..];
        let rest = match rest.starts_with('(') {
            true => rest.get(vb_close_paren(rest, 0)? + 1..)?.trim(),
            false => rest,
        };
        let member = c.get(2)?.as_str().to_string();
        rest.is_empty().then(|| VbBinding::Call { receiver: c.get(1).map(|m| m.as_str().to_string()), member })
    })
    .unwrap_or(VbBinding::Unknown)
}

/// `expr` up to the first whitespace followed by a `:` that is not `:=` (the fork's `split(/\s:(?!=)/)[0]`).
fn statement(expr: &str) -> &str {
    let cut = expr.char_indices().find(|&(i, ch)| {
        let after = &expr[i + ch.len_utf8()..];
        ch.is_whitespace() && after.starts_with(':') && !after[1..].starts_with('=')
    });
    cut.map_or(expr, |(i, _)| &expr[..i])
}

/// The built-in type a VB.NET conversion function returns, by its lowercased name (fork `VB_CONVERSIONS`,
/// vbnet-receivers.ts:85-90).
fn conversion(lower: &str) -> Option<&'static str> {
    Some(match lower {
        "cbool" => "Boolean",
        "cbyte" => "Byte",
        "cchar" => "Char",
        "cdate" => "Date",
        "cdbl" => "Double",
        "cdec" => "Decimal",
        "cint" => "Integer",
        "clng" => "Long",
        "cobj" => "Object",
        "csbyte" => "SByte",
        "cshort" => "Short",
        "csng" => "Single",
        "cstr" => "String",
        "cuint" => "UInteger",
        "culng" => "ULong",
        "cushort" => "UShort",
        _ => return None,
    })
}
