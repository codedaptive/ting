//! `scala_chain_admits`: can a later link of a Scala chain mean this candidate?

use crate::is_scala_extension_method::is_scala_extension_method;
use crate::scala_member_kinds::SCALA_MEMBER_KINDS;
use crate::scala_type_holder::scala_type_holder;
use resolve_scala_types::SCALA_TYPE_KINDS;
use resolve_receiver_words::shares_receiver_word;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Node;
use shared_model::NodeKind;

/// Whether a Scala name written as a later link of a chain, on `receiver` (`scala_receiver_name`), can mean `n`
/// (fork `name-matcher.ts:7684-7699`). A candidate in the site's own file is kept. A type or object is kept when
/// the receiver's last segment names what holds it: cats' `arbitrary[Int].map { … }` is no call of alleycats'
/// `object map`. A function is kept only when it is an `extension` method, never a package object's function. A
/// member is kept when the receiver shares a word with its owner (`shares_receiver_word`); any other kind is kept.
pub(crate) fn scala_chain_admits(
    n: &Node,
    receiver: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> bool {
    if n.file_path == r.file_path {
        return true;
    }
    if SCALA_TYPE_KINDS.contains(&n.kind) {
        let holder = scala_type_holder(n, ctx);
        return !holder.is_empty() && receiver.rsplit('.').next() == Some(holder.as_str());
    }
    if !SCALA_MEMBER_KINDS.contains(&n.kind) {
        return n.kind != NodeKind::Function || is_scala_extension_method(n, ctx);
    }
    !receiver.is_empty() && shares_receiver_word(receiver, n)
}
