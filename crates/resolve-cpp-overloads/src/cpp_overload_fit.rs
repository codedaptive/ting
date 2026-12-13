//! `cpp_overload_fit`: how well a C++ call's arguments fit one overload's parameters.

use resolve_call_syntax::split_top_level;
use resolve_cpp_syntax::strip_cpp_template_arguments;
use crate::cpp_overload_parameters::cpp_overload_parameters;
use crate::cpp_parameter_type::cpp_parameter_type;
use crate::cpp_without_comments::cpp_without_comments;
use resolve_base_model::context::ResolutionContext;
use shared_model::{Node, NodeKind};
use regex::Regex;
use std::sync::LazyLock;

/// The fork's `CppTypeCategory` (name-matcher.ts:19550): what kind of type a written C++ type is.
#[derive(Clone, Copy, PartialEq, Eq)]
enum TypeCategory {
    String,
    CString,
    Char,
    Number,
    Bool,
    Pointer,
    Null,
    Class,
}

const CHAR_TYPES: [&str; 5] = ["char", "wchar_t", "char8_t", "char16_t", "char32_t"];
/// A container's own integer aliases count too, by convention: nlohmann/json's `operator[](size_type idx)`.
const NUMBER_TYPES: [&str; 22] = [
    "int", "unsigned", "signed", "short", "long", "float", "double", "size_t", "ssize_t", "ptrdiff_t", "int8_t",
    "int16_t", "int32_t", "int64_t", "uint8_t", "uint16_t", "uint32_t", "uint64_t", "intptr_t", "uintptr_t",
    "size_type", "difference_type",
];
const STRING_TYPES: [&str; 6] = ["string", "wstring", "string_view", "wstring_view", "basic_string", "basic_string_view"];

static CATEGORY_WORDS: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"(?-u:\b)(?:const|volatile|struct|class|typename|enum)(?-u:\b)").ok());
/// A string literal, raw and prefixed ones too, or fmt's `FMT_STRING(…)`.
static STRING_LITERAL: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r#"^(?:u8|u|U|L)?R?"|^FMT_STRING\s*\("#).ok());
static WIDE_LITERAL: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r#"^LR?""#).ok());
static WIDE_PARAMETER: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"(?-u:\b)w(?:string|char_t|format|string_view)|wchar_t").ok());
static TEXT_PARAMETER: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"string|char|Char|format").ok());
static STRING_PARAMETER: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"string|char|Char|(?-u:\b)str(?-u:\b)").ok());
/// A template parameter that might be a string: `const S&`, `T* p`.
static SHORT_CLASS_PARAMETER: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"^(?:const\s+)?[A-Z][A-Za-z0-9_]{0,2}\s*[&*]{0,2}\s*[A-Za-z0-9_]*$").ok());

fn hits(re: &LazyLock<Option<Regex>>, text: &str) -> bool {
    re.as_ref().is_some_and(|re| re.is_match(text))
}

/// The category of the written C++ type `ty` (fork `cppTypeCategory`, name-matcher.ts:19565-19575).
fn type_category(ty: &str) -> TypeCategory {
    let stripped = strip_cpp_template_arguments(ty);
    let flat = CATEGORY_WORDS.as_ref().map_or(stripped.clone(), |re| re.replace_all(&stripped, " ").into_owned());
    let flat = flat.replace('&', " ");
    let flat = flat.trim();
    let mut words: Vec<&str> = flat.split(|c: char| c == '*' || c.is_whitespace()).filter(|w| !w.is_empty()).collect();
    if words.is_empty() {
        words.push("");
    }
    let tail = words[words.len() - 1];
    let last = tail.rsplit("::").find(|p| !p.is_empty()).unwrap_or(tail);
    if flat.contains('*') {
        let single = flat.matches('*').count() == 1;
        return if CHAR_TYPES.contains(&last) && single { TypeCategory::CString } else { TypeCategory::Pointer };
    }
    let char_word = |w: &&str| CHAR_TYPES.contains(w) || *w == "signed" || *w == "unsigned";
    match last {
        "nullptr_t" => TypeCategory::Null,
        "bool" => TypeCategory::Bool,
        _ if CHAR_TYPES.contains(&last) && words.iter().all(char_word) => TypeCategory::Char,
        _ if NUMBER_TYPES.contains(&last) || words.iter().all(|w| NUMBER_TYPES.contains(w)) => TypeCategory::Number,
        _ if STRING_TYPES.contains(&last) => TypeCategory::String,
        _ => TypeCategory::Class,
    }
}

/// Whether the parameter `p` is a pack: `T&&... args`, not the `...` inside `format_string<T...>`; each innermost
/// `<…>` is removed until none is left (fork `isCppParameterPack`, name-matcher.ts:33246-33251).
fn is_parameter_pack(p: &str) -> bool {
    static INNERMOST: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"<[^<>]*>").ok());
    let mut flat = p.to_owned();
    if let Some(re) = INNERMOST.as_ref() {
        while re.is_match(&flat) {
            flat = re.replace_all(&flat, "").into_owned();
        }
    }
    flat.contains("...")
}

/// What the string literal `arg` adds to the fit against the parameter `param`: a narrow literal never takes a wide
/// parameter or the reverse (-2); a pointer to anything but a character, a number, a `bool` or a character takes none
/// (-3); a string or character type by name takes one (+3), a short capitalized template parameter (`const S&`)
/// might (+1), and a class of another name counts against (-2).
fn literal_fit(arg: &str, param: &str) -> i32 {
    let category = type_category(&cpp_parameter_type(param));
    if hits(&WIDE_LITERAL, arg) != hits(&WIDE_PARAMETER, param) && hits(&TEXT_PARAMETER, param) {
        -2
    } else if matches!(category, TypeCategory::Pointer | TypeCategory::Number | TypeCategory::Bool | TypeCategory::Char) {
        -3
    } else if hits(&STRING_PARAMETER, param) {
        3
    } else if hits(&SHORT_CLASS_PARAMETER, param) {
        1
    } else {
        -2
    }
}

/// How well the call arguments `args` fit the parameters of the C or C++ function `n`, named `name`: -3 when their
/// count is below the parameters without a default or above all of them (a pack takes any number more); then, for each
/// string literal before a pack, its `literal_fit` against its parameter. -1 when `n` is no function or method, 0 when
/// its parameter list cannot be read (fork `cppOverloadFit`, name-matcher.ts:33269-33299).
pub(crate) fn cpp_overload_fit(n: &Node, name: &str, args: &[String], ctx: &dyn ResolutionContext) -> i32 {
    if !matches!(n.kind, NodeKind::Function | NodeKind::Method) {
        return -1;
    }
    let Some(list) = cpp_overload_parameters(n, name, ctx) else {
        return 0;
    };
    let params: Vec<String> =
        split_top_level(&cpp_without_comments(&list)).into_iter().filter(|p| p != "void").collect();
    let variadic = params.iter().any(|p| is_parameter_pack(p));
    let required = params.iter().filter(|p| !is_parameter_pack(p) && !p.contains('=')).count();
    let mut score = 0;
    if args.len() < required || (!variadic && args.len() > params.len()) {
        score -= 3;
    }
    for (arg, param) in args.iter().zip(&params) {
        if is_parameter_pack(param) {
            break;
        }
        if hits(&STRING_LITERAL, arg) {
            score += literal_fit(arg, param);
        }
    }
    score
}
