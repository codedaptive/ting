//! `receiver_names_owner`: is a receiver named after a method's owner, the way its language reads it?

use std::sync::LazyLock;

use regex::Regex;

use resolve_receiver_words::shares_receiver_word;
use resolve_base_model::context::file_lines;
use resolve_base_model::context::ResolutionContext;
use shared_model::Language;
use shared_model::Node;

/// A Dart extension's head and the type it is `on` (fork name-matcher.ts:6891); `\b` and `[A-Za-z0-9_]` are
/// ASCII, as JavaScript's `\b` and `\w` are.
static EXTENSION_ON: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"(?-u:\b)extension\s+[A-Za-z0-9_]*\s*(?:<[^>]*>)?\s*on\s+([A-Za-z0-9_<>, ?]+?)\s*\{").ok()
});
/// The type-argument punctuation an `on` type loses before its words are read (`Rx<String>` reads `RxString`).
static TYPE_PUNCTUATION: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"[<>, ?]+").ok());

/// Whether a receiver is named after `method`'s owner (fork `receiverNamesOwner`, name-matcher.ts:6878-6894): a shared
/// word or the owner's name (`shares_receiver_word`). A Dart method declared in an `extension … on T` is owned, for
/// this, by `T` with its type punctuation dropped: getx's `ext.endsWith(".avi")` on a String shares a word with
/// `RxStringExt`, none with its `Rx<String>`. The extension is the first Dart node named after the method's owner in
/// the method's file, its head read from its start line. A Ruby method is owned, for this, by the class or module
/// that declares it, not the modules around that one (:6880-6885): `Sinatra::Cookies::Jar` is no `bad_cookies`; a
/// Ruby method with no owner in its qualified name names none. The fork's Go rule (the owner's name itself) comes
/// with Go.
pub(crate) fn receiver_names_owner(receiver: &str, method: &Node, ctx: &dyn ResolutionContext) -> bool {
    if method.language == Language::Ruby {
        return ruby_owner_named(receiver, method);
    }
    match dart_extension_on(method, ctx) {
        Some(on) => {
            let mut owned_by_on = method.clone();
            owned_by_on.qualified_name = format!("{on}::{}", method.name);
            shares_receiver_word(receiver, &owned_by_on)
        }
        None => shares_receiver_word(receiver, method),
    }
}

/// Whether `receiver` shares a word with, or is the name of, the last segment of the Ruby method's owner path.
fn ruby_owner_named(receiver: &str, method: &Node) -> bool {
    let Some(cut) = method.qualified_name.rfind("::").filter(|&cut| cut > 0) else {
        return false;
    };
    let owner = method.qualified_name[..cut].rsplit("::").next().unwrap_or_default();
    let mut owned_by_class = method.clone();
    owned_by_class.qualified_name = format!("{owner}::{}", method.name);
    shares_receiver_word(receiver, &owned_by_class)
}

/// The `on` type of the Dart extension declaring `method`, its `<>, ?` runs removed; `None` for a method of any other
/// language or owner, or an unreadable file.
fn dart_extension_on(method: &Node, ctx: &dyn ResolutionContext) -> Option<String> {
    if method.language != Language::Dart {
        return None;
    }
    let cut = method.qualified_name.rfind("::").filter(|&cut| cut > 0)?;
    let owner = method.qualified_name[..cut].rsplit("::").next().filter(|owner| !owner.is_empty())?;
    let decl = ctx
        .get_nodes_by_name(owner)
        .into_iter()
        .find(|n| n.language == Language::Dart && n.file_path == method.file_path)?;
    let lines = file_lines(ctx, &decl.file_path)?;
    let line = lines.get((decl.start_line as usize).checked_sub(1)?)?;
    let on = EXTENSION_ON.as_ref()?.captures(line)?.get(1)?.as_str();
    Some(TYPE_PUNCTUATION.as_ref()?.replace_all(on, "").into_owned())
}
