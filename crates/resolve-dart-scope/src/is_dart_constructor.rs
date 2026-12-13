//! `is_dart_constructor`: is a Dart method a named constructor?

use resolve_name_memo::ExactNameMemo;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::source_text::is_js_word_char;
use ::resolve_base::source_text::rust_byte_column;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;

/// The modifiers the fork lets stand before a named constructor's `Owner.name`.
const MODIFIERS: [&str; 3] = ["const", "factory", "external"];

/// Whether the Dart method `n` is a named constructor (fork `isDartConstructor`, `name-matcher.ts:5089-5103`):
/// `Foo.named(…)`, `factory Foo.of(…)`, `const Foo.value(…)`, read from its declaration line at its column. Dart
/// reaches one only through its class, never by a bare name: a parameter `value` passed on is not
/// `const BlocProvider.value(…)`. `start_column` is read as UTF-16 units, as the fork's string slice does. The file
/// is read through `memo`, once per resolver.
pub fn is_dart_constructor(n: &Node, ctx: &dyn ResolutionContext, memo: &ExactNameMemo) -> bool {
    if n.language != Language::Dart || n.kind != NodeKind::Method {
        return false;
    }
    let Some(owner) = n
        .qualified_name
        .rsplit_once("::")
        .and_then(|(path, _)| path.rsplit("::").next())
        .filter(|owner| !owner.is_empty())
    else {
        return false;
    };
    let Some(file) = memo.file(ctx, &n.file_path) else {
        return false;
    };
    let Some(line) = (n.start_line as usize).checked_sub(1).and_then(|index| file.lines.get(index)) else {
        return false;
    };
    declares(&line[rust_byte_column(line, n.start_column)..], owner, &n.name)
}

/// The fork's `^(?:(?:const|factory|external)\s+)*<owner>\s*\.\s*<name>(?![\w$])` on `head`, matched by hand so no
/// pattern is built per candidate: `Owner . name` with no identifier character after it, here or after a modifier
/// and the whitespace that must follow it.
fn declares(head: &str, owner: &str, name: &str) -> bool {
    let named = head
        .strip_prefix(owner)
        .and_then(|rest| rest.trim_start().strip_prefix('.'))
        .and_then(|rest| rest.trim_start().strip_prefix(name))
        .is_some_and(|rest| !rest.starts_with(is_js_word_char));
    named
        || MODIFIERS.iter().any(|modifier| {
            head.strip_prefix(modifier).is_some_and(|rest| {
                let after = rest.trim_start();
                after.len() < rest.len() && declares(after, owner, name)
            })
        })
}
