//! `cpp_declarator_type`: the type one line of C++ declares a variable or parameter with.

use std::sync::LazyLock;

use resolve_cpp_syntax::strip_cpp_template_arguments;
use crate::is_cpp_word_char::is_cpp_word_char;
use crate::non_type_tokens::NON_TYPE_TOKENS;
use regex::Regex;

/// cv-qualifiers and `__restrict` around a declarator's `*` or `&` (fork `CPP_DECLARATOR_CV`, name-matcher.ts:16611).
const CV: &str = r"(?-u:\b)(?:const|volatile|__restrict__|__restrict)(?-u:\b)";
/// Nullability annotations and ALL-CAPS macros a `*` or `&` may carry: `Arena* PROTOBUF_NULLABLE arena` (fork
/// `CPP_DECLARATOR_ANNOTATION`, name-matcher.ts:16618).
const ANNOTATION: &str = r"(?-u:\b)(?:absl_nonnull|absl_nullable|absl_nullability_unknown|_Nonnull|_Nullable|_Null_unspecified|[A-Z][A-Z0-9]*_[A-Z0-9_]*)(?-u:\b)";
/// A function wrapper's type, whose template argument is a function type: `std::function<Iterator*()>` (fork
/// `CPP_FUNCTION_WRAPPER_TYPE`, name-matcher.ts:16623).
const WRAPPER: &str = r"(?:::\s*)?(?:std\s*::\s*(?:function|move_only_function|copyable_function)|absl\s*::\s*(?:FunctionRef|AnyInvocable))\s*<[^;={}]*>";
/// A template argument list nested up to three deep, its brackets paired (fork `CPP_TEMPLATE_ARGUMENTS`,
/// name-matcher.ts:16631).
const TEMPLATE_ARGUMENTS: &str = r"<(?:[^<>;=(){}]|<(?:[^<>;=(){}]|<[^<>;=(){}]*>)*>)*>";

/// A declared type ending the text, as the fork's declarator pattern reads one (fork `CPP_DECLARATOR_TYPE`,
/// name-matcher.ts:16641). The `regex` crate has no look-behind, so `type_at_end` drops a leading `::` the fork's
/// `(?<![\w>):])` refuses.
static TYPE_AT_END: LazyLock<Option<Regex>> = LazyLock::new(|| {
    let name = r"[A-Za-z_][A-Za-z0-9_:]*";
    let head = format!(r"(?:{WRAPPER}|(?:::\s*)?{name}(?:\s*{TEMPLATE_ARGUMENTS}(?:\s*::\s*{name})?)?)");
    Regex::new(&format!(r"{head}(?:\s*(?:{CV}|[*&]+(?:\s*{ANNOTATION})*))*\s*$")).ok()
});
/// What may follow a declared name: annotation macro calls (`GUARDED_BY(mutex_)`, fork `CPP_TRAILING_ANNOTATION`,
/// name-matcher.ts:16645), then `;`, `=`, `,`, `)`, `[`, `{`, `(` or the end of the line.
static AFTER_NAME: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"^(?:\s*[A-Z][A-Z0-9]*_[A-Z0-9_]*\s*\([^()]*\))*\s*(?:[;=,)\[{(]|$)").ok()
});
/// A range-`for` declaration up to its single `:`: `for (const Foo& x : xs)` (fork `CPP_RANGE_FOR_DECLARATION`,
/// name-matcher.ts:17026); the character after the `:` stands for the fork's `(?!:)`.
static RANGE_FOR: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r#"(?-u:\b)for\s*\(([^;=(){}?."']*?)(?-u:\b)([A-Za-z_][A-Za-z0-9_]*)\s*:(?:[^:]|$)"#).ok()
});
static WRAPPER_AT_START: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(&format!("^{WRAPPER}")).ok());
static CV_WORDS: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"(?-u:\b)(?:const|volatile|mutable|typename|class|struct|__restrict__|__restrict)(?-u:\b)").ok()
});
static ANNOTATED: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(&format!(r"([*&])\s*(?:{ANNOTATION}\s*)+")).ok());

/// May a declarator of the name at `start..end` of `line` end there, by the characters before and at its end? A
/// type comes first: a word, or the `:`, `>`, `*` or `&` it can end with (fork `cppDeclaratorMayEndAt`,
/// name-matcher.ts:16693-16708).
fn may_end_at(line: &str, start: usize, end: usize) -> bool {
    let head = &line[..start];
    let Some(last) = head.trim_end().chars().next_back() else {
        return false;
    };
    let word_ok = !is_cpp_word_char(last) || head.len() != head.trim_end().len();
    let mark_ok = is_cpp_word_char(last) || !last.is_ascii() || matches!(last, ':' | '>' | '*' | '&');
    word_ok && mark_ok && !line[end..].starts_with(is_cpp_word_char)
}

/// The declared type that ends `text`, as written, or `None` when none does.
fn type_at_end(text: &str) -> Option<&str> {
    let found = TYPE_AT_END.as_ref()?.find(text)?;
    let ty = found.as_str().trim_end();
    let behind = text[..found.start()].chars().next_back();
    if ty.starts_with("::") && behind.is_some_and(|c| is_cpp_word_char(c) || matches!(c, '>' | ')' | ':')) {
        return Some(ty.trim_start_matches(':').trim_start());
    }
    Some(ty)
}

/// The type `ty` normalized for C++ lookup, its qualification kept, and whether it is a pointer; `None` for a
/// function wrapper or a non-type word (fork `cppDeclaratorType` and `normalizeCppTypeName`,
/// name-matcher.ts:16586-16607 and 16755-16782).
fn written(ty: &str) -> Option<(String, bool)> {
    if WRAPPER_AT_START.as_ref()?.is_match(ty) {
        return None;
    }
    let bare = CV_WORDS.as_ref()?.replace_all(&strip_cpp_template_arguments(ty), " ").into_owned();
    let bare = ANNOTATED.as_ref()?.replace_all(&bare, "$1 ");
    let pointer = bare.contains('*');
    let spaced = bare.replace(['*', '&'], " ").split_whitespace().collect::<Vec<_>>().join(" ");
    let joined = spaced.replace(" ::", "::").replace(":: ", "::");
    let last = joined.rsplit("::").next().unwrap_or_default();
    (!last.is_empty() && !NON_TYPE_TOKENS.contains(&last)).then_some((joined, pointer))
}

/// The type a range-based `for` on `line` declares `name` with (fork `cppRangeForDeclaration`,
/// name-matcher.ts:17037-17045).
fn range_for_type(line: &str, name: &str) -> Option<(String, bool)> {
    if !line.contains("for") {
        return None;
    }
    let declared = RANGE_FOR.as_ref()?.captures_iter(line).find(|c| &c[2] == name)?;
    written(type_at_end(declared.get(1)?.as_str())?)
}

/// On one line of C++ code with its comments removed, the type that declares the variable or parameter `name`, as
/// `(written, pointer)`: `written` is the type normalized for C++ lookup with its qualification kept
/// (`const argparse::ArgumentParser &` gives `argparse::ArgumentParser`, `auto` stays `auto`), `pointer` whether a
/// `*` outside template arguments declares it. `None` when the line only uses `name`, or its type is a non-type
/// word or a function wrapper (fork `matchCppDeclarator` and `cppDeclaresNoName`, name-matcher.ts:16715-16732, over
/// `buildDeclaratorRegex`'s pattern, :16655-16659).
pub fn cpp_declarator_type(line: &str, name: &str) -> Option<(String, bool)> {
    if name.is_empty() {
        return None;
    }
    let after = AFTER_NAME.as_ref()?;
    for (start, _) in line.match_indices(name) {
        let end = start + name.len();
        if !may_end_at(line, start, end) || !after.is_match(&line[end..]) {
            continue;
        }
        if let Some(ty) = type_at_end(&line[..start]) {
            return written(ty);
        }
    }
    range_for_type(line, name)
}
