//! `dotnet_type_position_filter`: the candidates a C# or VB.NET name written as a type may keep.

use resolve_name_memo::ExactNameMemo;
use resolve_name_memo::ref_line;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::EdgeKind;
use shared_model::Language;
use shared_model::Node;
use shared_model::NodeKind;
use shared_model::ReferenceKind;
use regex::Regex;
use std::sync::LazyLock;

/// The patterns of the fork's `isDotNetTypeRef` (`name-matcher.ts:4597-4613`), in that order: the plain name; VB's
/// `As`/`New`/`Of` before it; C#'s `new` before it; a declaration's name after it, unless the word after is a pattern
/// keyword; a generic, `[]` or `[,]` after it; and a generic argument (`, ` or `>` after, an open `<` before).
/// JavaScript's `\b` and `\w` are ASCII, hence `(?-u:\b)` and the ASCII classes.
static PATTERNS: LazyLock<Result<[Regex; 8], regex::Error>> = LazyLock::new(|| {
    Ok([
        Regex::new(r"^[A-Za-z_][A-Za-z0-9_]*$")?,
        Regex::new(r"(?i)(?-u:\b)(?:As|New|Of)\s+$")?,
        Regex::new(r"(?-u:\b)new\s+$")?,
        Regex::new(r"^\s+@?[A-Za-z_]")?,
        Regex::new(r"^\s+(?:is|as|and|or|not|when|in|switch|with)(?-u:\b)")?,
        Regex::new(r"^<|^\[\s*[,\]]")?,
        Regex::new(r"^\s*[,>]")?,
        Regex::new(r"<[^<>()]*$")?,
    ])
});

/// Whether `r` is written in a .NET type position (fork `isDotNetTypeRef`, `name-matcher.ts:4594-4614`): a C# or
/// VB.NET `references`, `instantiates`, `type_of` or `returns` reference by a plain name; an `instantiates` always
/// (its column is the `new`), else read from the source at its column: `Type name`, `List<int>`, `Type?`, `Type[]`,
/// `new Type`, a generic's argument, VB's `As Type` / `New Type` / `Of Type`. A member read (`Builder.Services`) or a
/// method group (`MapGet("/x", GetItems)`) is none.
fn is_dotnet_type_ref(r: &UnresolvedRef, ctx: &dyn ResolutionContext, memo: &ExactNameMemo) -> Option<bool> {
    let [plain, vb_keyword, new, declares, pattern_word, shaped, argument, open] = PATTERNS.as_ref().ok()?;
    let ReferenceKind::Edge(kind) = r.reference_kind else {
        return Some(false);
    };
    let positional = matches!(kind, EdgeKind::References | EdgeKind::TypeOf | EdgeKind::Returns);
    let dotnet = matches!(r.language, Language::Csharp | Language::Vbnet);
    if !dotnet || !(positional || kind == EdgeKind::Instantiates) || !plain.is_match(&r.reference_name) {
        return Some(false);
    }
    if kind == EdgeKind::Instantiates {
        return Some(true);
    }
    let (line, column) = ref_line(r, ctx, memo)?;
    let (before, rest) = line.split_at_checked(column)?;
    let Some(after) = rest.strip_prefix(r.reference_name.as_str()) else {
        return Some(false);
    };
    if r.language == Language::Vbnet {
        return Some(vb_keyword.is_match(before));
    }
    if new.is_match(before) {
        return Some(true);
    }
    if declares.is_match(after) {
        return Some(!pattern_word.is_match(after));
    }
    // `^\?(?![.?\[])`: a nullable type, not a `?.`, `??` or `?[` after a value.
    let nullable = after.strip_prefix('?').is_some_and(|tail| !tail.starts_with(['.', '?', '[']));
    Some(shaped.is_match(after) || nullable || (argument.is_match(after) && open.is_match(before)))
}

/// The .NET branch of the fork's `matchByExactName` filter (`name-matcher.ts:14546`, `14609`): `None` unless `r` is
/// written in a type position (`is_dotnet_type_ref`; a line the file lacks is none), else a predicate that drops a
/// candidate that cannot name a type (fork `canNameInTypePosition`, `:4626-4629`): a property, a method (a constructor
/// is one), an enum member, a field or a constant shares the type's name, not its meaning.
pub(crate) fn dotnet_type_position_filter<'a>(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memo: &ExactNameMemo,
) -> Option<Box<dyn Fn(&Node) -> bool + 'a>> {
    if !is_dotnet_type_ref(r, ctx, memo)? {
        return None;
    }
    Some(Box::new(|n: &Node| {
        !matches!(
            n.kind,
            NodeKind::Property | NodeKind::Method | NodeKind::EnumMember | NodeKind::Field | NodeKind::Constant
        )
    }))
}
