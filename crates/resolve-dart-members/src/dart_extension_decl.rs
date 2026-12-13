//! `dart_extension_decl`: the Dart `extension` a class node stands for.

use std::sync::LazyLock;
use regex::Regex;
use resolve_name_memo::ExactNameMemo;
use resolve_base_model::context::ResolutionContext;
use shared_model::{Language, Node, NodeKind};
use std::sync::{Arc, PoisonError};
use resolve_dart_memo::DartExtensionOwner;
use resolve_dart_scope::DartHead;
use resolve_member_types::class_type_parameters;

/// How many lines past its first the head is read (fork `name-matcher.ts:6906`, `n.startLine + 5`): room for the
/// annotations a declaration starts with.
const HEAD_LINES: u32 = 5;

/// The annotations (`@internal`, `@Foo(…)` with one level of nested parentheses) and `//` comments a head starts
/// with (fork `name-matcher.ts:6907`).
static LEADING: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"^\s*(?:(?:@[A-Za-z0-9_$.]+(?:\s*\((?:[^()]|\([^()]*\))*\))?|//[^\n]*)\s*)*").ok()
});
/// The `extension` keyword (fork `:6908`); an `extension type` is no extension.
static EXTENSION: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"^extension(?-u:\b)").ok());
static EXTENSION_TYPE: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"^extension\s+type(?-u:\b)").ok());
/// `extension on X`, or `extension<…> on X` with type parameters nested up to three deep: no name (fork `:6912`).
static UNNAMED: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"^extension\s*(?:<(?:[^<>]|<(?:[^<>]|<[^<>]*>)*>)*>)?\s*on(?-u:\b)").ok()
});

/// The Dart `extension` declaration the class node `n` stands for, read from its head past the annotations and `//`
/// comments it starts with (riverpod's `@internal extension ContainerReadElement on ProviderContainer`):
/// `Some(named)`, `named` false for `extension on X` and for a generic `extension<T> on X`, which has no name either;
/// `None` for any other declaration, an `extension type` included, or an unreadable file (fork `dartExtensionDecl`,
/// `name-matcher.ts:6903-6913`). The file is read through `memo`.
pub fn dart_extension_decl(n: &Node, ctx: &dyn ResolutionContext, memo: &ExactNameMemo) -> Option<bool> {
    if n.language != Language::Dart || n.kind != NodeKind::Class {
        return None;
    }
    let (leading, extension, extension_type, unnamed) =
        (LEADING.as_ref()?, EXTENSION.as_ref()?, EXTENSION_TYPE.as_ref()?, UNNAMED.as_ref()?);
    let file = memo.file(ctx, &n.file_path)?;
    let from = (n.start_line.saturating_sub(1) as usize).min(file.lines.len());
    let to = (n.end_line.min(n.start_line.saturating_add(HEAD_LINES)) as usize).clamp(from, file.lines.len());
    let text = file.lines[from..to].join("\n");
    let head = leading.find(&text).map_or(text.as_str(), |m| &text[m.end()..]);
    if !extension.is_match(head) || extension_type.is_match(head) {
        return None;
    }
    Some(!unnamed.is_match(head))
}

/// The extension `member` is declared in (fork `dartExtensionOwner`, `name-matcher.ts:6241-6260`): the class node of
/// its file whose qualified name owns it and whose lines hold its first, read as an extension
/// (`dart_extension_decl`). Its `on` types are the head's supertypes (`DartHead::of`), and it is universal when it is
/// `on` exactly one type and that is a type parameter it declares (`extension ObjectX<T> on T`). `None` for a
/// class's, mixin's or enum's member, or a member owned by nothing. Kept in `memo` per member id until
/// `DartMemo::clear`; worked out with the chain memo's lock released.
pub(crate) fn dart_extension_owner_of(
    member: &Node,
    ctx: &dyn ResolutionContext,
    memo: &ExactNameMemo,
) -> Option<Arc<DartExtensionOwner>> {
    if let Some(known) = memo.dart.chain.lock().unwrap_or_else(PoisonError::into_inner).extension_owners.get(&member.id) {
        return known.clone();
    }
    let found = owner_of(member, ctx, memo).map(Arc::new);
    memo.dart.chain.lock().unwrap_or_else(PoisonError::into_inner).extension_owners.insert(member.id.clone(), found.clone());
    found
}

/// The extension owning `member`, read afresh.
fn owner_of(member: &Node, ctx: &dyn ResolutionContext, memo: &ExactNameMemo) -> Option<DartExtensionOwner> {
    let (owner_qn, _) = member.qualified_name.rsplit_once("::").filter(|(qn, _)| !qn.is_empty())?;
    let owner = ctx.get_nodes_in_file(&member.file_path).into_iter().find(|n| {
        n.qualified_name == owner_qn
            && n.kind == NodeKind::Class
            && n.start_line <= member.start_line
            && n.end_line >= member.start_line
    })?;
    let named = dart_extension_decl(&owner, ctx, memo)?;
    let on = DartHead::of(&owner, ctx).supers;
    let universal = on.len() == 1 && class_type_parameters(&owner, ctx).contains(&on[0]);
    Some(DartExtensionOwner { on, named, universal })
}
