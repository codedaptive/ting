//! `@Value` config-key bindings (fork 4fdda779 src/resolution/frameworks/java.ts:95-135).

use crate::canonical_config_key::canonical_config_key;
use crate::spring_config_constants::spring_config_constants;
use ::resolve_base_model::context::ResolutionContext;
use ::resolve_base_model::types::{ResolvedBy, ResolvedRef, UnresolvedRef};
use ::shared_model::{EdgeKind, Language, Node, ReferenceKind};
use regex::Regex;
use std::sync::LazyLock;

// java.ts:129: a base config file, no profile.
static BASE_CONFIG: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"(?i-u)^(application|bootstrap)\.(yml|yaml|properties)$").ok());

/// A candidate's rank: a base file before a profile variant, then the shorter basename (UTF-16 units).
fn score(node: &Node) -> usize {
    let base = node.file_path.rsplit('/').next().unwrap_or(&node.file_path);
    let profile = !BASE_CONFIG.as_ref().is_some_and(|re| re.is_match(base));
    usize::from(profile) * 1000 + base.encode_utf16().count()
}

/// For a Java or Kotlin `References` reference whose name is dotted and holds no `::`, the config key equal to it
/// under relaxed binding: one match at 0.9; of several (the same key in `application.yml` and
/// `application-dev.yml`), the best `score`, the first on a tie, at 0.75. Gated on `References`: `@Value` bindings
/// are emitted as such, and the far more numerous dotted `Calls` (`list.add()`) would each scan every config key.
pub(crate) fn resolve_config_key(r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Option<ResolvedRef> {
    if r.reference_kind != ReferenceKind::Edge(EdgeKind::References)
        || !matches!(r.language, Language::Java | Language::Kotlin)
        || !r.reference_name.contains('.')
        || r.reference_name.contains("::")
    {
        return None;
    }
    let key = canonical_config_key(&r.reference_name);
    let candidates: Vec<Node> = spring_config_constants(ctx)
        .into_iter()
        .filter(|node| canonical_config_key(&node.qualified_name) == key)
        .collect();
    let confidence = if candidates.len() == 1 { 0.9 } else { 0.75 };
    let best = candidates.into_iter().reduce(|a, b| if score(&a) <= score(&b) { a } else { b })?;
    Some(ResolvedRef::new(r, &best.id, confidence, ResolvedBy::Framework))
}

/// For a `{prefix}:prefix` reference, the config key under `prefix` (relaxed binding: `canonical_config_key` of
/// both) with the shortest canonical key, the first on a tie, at 0.85: the closest binding point, since there is no
/// node for a subtree. `None` for another reference or when no key is under the prefix.
pub(crate) fn resolve_config_prefix(r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Option<ResolvedRef> {
    let prefix = canonical_config_key(r.reference_name.strip_suffix(":prefix")?);
    let best = spring_config_constants(ctx)
        .into_iter()
        .map(|node| (canonical_config_key(&node.qualified_name), node))
        .filter(|(key, _)| key.starts_with(&prefix))
        .reduce(|a, b| if a.0.encode_utf16().count() <= b.0.encode_utf16().count() { a } else { b })?;
    Some(ResolvedRef::new(r, &best.1.id, 0.85, ResolvedBy::Framework))
}
