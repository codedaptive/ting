//! `declared_supertypes`: the supertypes a class declaration names, by name.

use resolve_base_cache::cached_regex::cached_regex;
use resolve_base_model::context::file_lines;
use resolve_base_model::context::ResolutionContext;
use resolve_rank::ts_class_head;
use resolve_member_types::class_head_supertypes;
use resolve_swift_call_shape::swift_decl_of;
use shared_model::Language;
use shared_model::Node;

/// The simple names a class declaration extends or conforms to, read from its source (fork `declaredSupertypes`):
/// for Swift every declaration and extension of the name (`swift_decl_of`, the standard library's and UIKit's own
/// first), for Java, C# and Kotlin the class's head (`class_head_supertypes`), for TS, TSX, JS and JSX the name its
/// head `extends` (fork 4fdda779 name-matcher.ts:23161-23162; `implements` is not read), for PHP the name `extends`
/// names in the class's first three lines joined by a space (:23142-23143, :23160), for Pascal the names in the
/// parentheses of its head's `= class(...)` (`pascal_head_supertypes`). The Pascal scope resolver's
/// `driver/pascal/pascal_supertypes` memoizes this reader's Pascal answer.
/// The fork's Dart, Objective-C, Scala, Python and Ruby readers come with those languages; until then they name
/// none.
pub fn declared_supertypes(cls: &Node, ctx: &dyn ResolutionContext) -> Vec<String> {
    match cls.language {
        Language::Swift => swift_decl_of(&cls.name, ctx).0,
        Language::Java | Language::Csharp | Language::Kotlin => class_head_supertypes(cls, ctx),
        Language::Php | Language::Typescript | Language::Tsx | Language::Javascript | Language::Jsx => {
            let lines = file_lines(ctx, &cls.file_path).unwrap_or_default();
            let head = match cls.language {
                Language::Php => lines
                    .iter()
                    .skip(cls.start_line.saturating_sub(1) as usize)
                    .take(3)
                    .map(String::as_str)
                    .collect::<Vec<_>>()
                    .join(" "),
                _ => ts_class_head(&lines, cls),
            };
            cached_regex(r"(?-u:\b)extends\s+([A-Za-z0-9_.\\]+)")
                .and_then(|re| re.captures(&head).map(|c| names(&c[1])))
                .unwrap_or_default()
        }
        Language::Pascal => pascal_head_supertypes(cls, ctx),
        _ => Vec::new(),
    }
}

/// The names in the parentheses of `= class(TBase, IFoo)`, `sealed` or `abstract` allowed before them, any case,
/// read over the class's line and the two after it joined by one space; none when the head has no such list (matches
/// fork name-matcher.ts:23142-23147).
fn pascal_head_supertypes(cls: &Node, ctx: &dyn ResolutionContext) -> Vec<String> {
    let lines = file_lines(ctx, &cls.file_path).unwrap_or_default();
    let start = usize::try_from(cls.start_line.saturating_sub(1)).unwrap_or(usize::MAX);
    let head = lines.iter().skip(start).take(3).map(String::as_str).collect::<Vec<_>>().join(" ");
    cached_regex(r"(?i)=\s*class\s*(?:sealed|abstract)?\s*\(([^)]*)\)")
        .and_then(|re| re.captures(&head).map(|c| names(&c[1])))
        .unwrap_or_default()
}

/// The names in a supertype list, each by its last segment after `::`, `.` or `\`, without Python's `metaclass` and
/// `object` (fork `names`, name-matcher.ts:23144-23145). `\w` is ASCII, as in JS.
fn names(text: &str) -> Vec<String> {
    let (Some(word), Some(separator)) = (
        cached_regex(r"[A-Za-z_][A-Za-z0-9_.:\\]*"),
        cached_regex(r"::|\.|\\"),
    ) else {
        return Vec::new();
    };
    word.find_iter(text)
        .filter_map(|m| separator.split(m.as_str()).last().map(str::to_string))
        .filter(|w| w != "metaclass" && w != "object")
        .collect()
}
